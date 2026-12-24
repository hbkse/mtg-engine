//! Behaviour tests for The Lost Caverns of Ixalan Commander (LCC) multicolor
//! cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.is_token && o.card.name == format!("{name} Token")
        })
        .collect()
}

fn try_targets(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
}

/// Runs to P0's beginning of combat with its trigger on the stack or asking
/// for its targets.
fn to_combat_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// The card a discover offers to cast, by name.
fn discovered(s: &GameState) -> String {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => s.object(*card).unwrap().card.name.clone(),
        other => panic!("expected the discover cast, got {other:?}"),
    }
}

/// Admiral Brass mills four as it enters.
#[test]
fn admiral_brass_mills_four() {
    let s = Scenario::new()
        .hand(P0, &[ADMIRAL_BRASS_UNSINKABLE])
        .library(P0, &[SWAB_GOBLIN, FOREST, FOREST, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&play(&s, P0, &ADMIRAL_BRASS_UNSINKABLE, vec![]));
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Admiral Brass returns a Pirate creature card as a 4/4 with haste this
/// turn and a finality counter, which exiles it; or not, if you decline.
#[test]
fn admiral_brass_returns_a_pirate_as_a_4_4() {
    let s = Scenario::new()
        .battlefield(P0, &[ADMIRAL_BRASS_UNSINKABLE, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[SWAB_GOBLIN, GRIZZLY_BEARS])
        .graveyard(P1, &[SWAB_GOBLIN])
        .hand(P0, &[MURDER])
        .unknown_library(P1, 5)
        .build();
    let goblin = s.find_in_graveyard(P0, &SWAB_GOBLIN).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &SWAB_GOBLIN).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = to_combat_trigger(&s);
    for wrong in [bears, theirs] {
        assert!(try_targets(&s, vec![Target::Object(wrong)]).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(goblin)]));
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_graveyard(P0, &SWAB_GOBLIN).is_some());
    let s = option(&s, P0, 1);
    let goblin = bf(&s, P0, &SWAB_GOBLIN);
    assert_eq!(pt(&s, goblin), (4, 4));
    assert!(s.has_keyword(goblin, Keyword::Haste));
    assert_eq!(
        s.object(goblin).unwrap().counter(&CounterKind::finality()),
        1
    );

    // It stays a 4/4 but loses haste.
    let later = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(pt(&later, goblin), (4, 4));
    assert!(!later.has_keyword(goblin, Keyword::Haste));

    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(goblin)],
        Payment::tap(&swamps),
    ));
    exiled(&s, &SWAB_GOBLIN);
    assert!(s.find_in_graveyard(P0, &SWAB_GOBLIN).is_none());
}

/// Carmen grows and gains life for any player's sacrifice, before the spell
/// it paid for resolves, and triggers for its own.
#[test]
fn carmen_sees_every_sacrifice() {
    for player in [P0, P1] {
        let s = Scenario::new()
            .active_player(player)
            .battlefield(P0, &[CARMEN_CRUEL_SKYMARCHER])
            .battlefield(player, &[GRIZZLY_BEARS])
            .hand(player, &[VILLAGE_RITES])
            .mana(player, ManaType::Black, 1)
            .unknown_library(player, 3)
            .build();
        let carmen = bf(&s, P0, &CARMEN_CRUEL_SKYMARCHER);
        let bears = bf(&s, player, &GRIZZLY_BEARS);
        let s = cast(&s, player, &VILLAGE_RITES, vec![], sacrificing(bears));
        assert_eq!(s.stack.len(), 2);
        let s = resolve_top(&s);
        assert_eq!(s.stack.len(), 1, "before Village Rites");
        assert_eq!(pt(&s, carmen), (3, 3));
        assert_eq!(s.player(P0).life, 21);
        assert_eq!(s.player(P1).life, 20);
    }
    let s = Scenario::new()
        .battlefield(P0, &[CARMEN_CRUEL_SKYMARCHER])
        .hand(P0, &[VILLAGE_RITES])
        .mana(P0, ManaType::Black, 1)
        .unknown_library(P0, 3)
        .build();
    let carmen = bf(&s, P0, &CARMEN_CRUEL_SKYMARCHER);
    let s = cast(&s, P0, &VILLAGE_RITES, vec![], sacrificing(carmen));
    assert_eq!(resolve_stack(&s).player(P0).life, 21);
}

/// Carmen's attack returns up to one permanent card no bigger than its
/// power, judged again as the ability resolves (ruling).
#[test]
fn carmen_returns_a_small_permanent_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CARMEN_CRUEL_SKYMARCHER])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, HILL_GIANT])
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[LAST_GASP])
        .battlefield(P0, &[SWAMP, SWAMP])
        .build();
    let carmen = bf(&s, P0, &CARMEN_CRUEL_SKYMARCHER);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let card = |s: &GameState, p: PlayerId, c: &OracleId| {
        Target::Object(s.find_in_graveyard(p, c).unwrap())
    };
    let s = attack(&to_declare_attackers(&s), P0, &[carmen], P1);
    for wrong in [
        card(&s, P0, &LIGHTNING_BOLT),
        card(&s, P0, &HILL_GIANT),
        card(&s, P1, &BEAR_CUB),
    ] {
        assert!(try_targets(&s, vec![wrong]).is_err());
    }
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.player(P0).graveyard.len(), 4);
    let land = resolve_top(&choose_targets(&s, P0, vec![card(&s, P0, &FOREST)]));
    assert!(land.find_on_battlefield(P0, &FOREST).is_some());
    let s = choose_targets(&s, P0, vec![card(&s, P0, &GRIZZLY_BEARS)]);
    let returned = resolve_top(&s);
    assert!(returned.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());

    // Carmen at -1 power (as it last existed): the target is illegal.
    let s = cast(
        &s,
        P0,
        &LAST_GASP,
        vec![Target::Object(carmen)],
        Payment::tap(&swamps),
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Clavileño makes an attacking Vampire a Demon too, for good, and it
/// leaves a tapped Vampire Demon and a card behind as it dies.
#[test]
fn clavileno_blesses_an_attacking_vampire() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CLAVILENO_FIRST_OF_THE_BLESSED,
                QUEENS_BAY_SOLDIER,
                GRIZZLY_BEARS,
                SWAMP,
                SWAMP,
                SWAMP,
            ],
        )
        .hand(P0, &[MURDER])
        .library(P0, &[FOREST])
        .unknown_library(P1, 5)
        .build();
    let clavileno = bf(&s, P0, &CLAVILENO_FIRST_OF_THE_BLESSED);
    let soldier = bf(&s, P0, &QUEENS_BAY_SOLDIER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let attackers = to_declare_attackers(&s);
    let alone = attack(&attackers, P0, &[bears], P1);
    assert!(
        alone.pending.is_none() && alone.stack.is_empty(),
        "no Vampire"
    );
    let s = attack(&attackers, P0, &[soldier, bears], P1);
    for wrong in [clavileno, bears] {
        assert!(try_targets(&s, vec![Target::Object(wrong)]).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(soldier)]));
    let later = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    for s in [&s, &later] {
        let now = s.characteristics(soldier).unwrap();
        for subtype in ["Vampire", "Soldier", "Demon"] {
            assert!(now.has_subtype(subtype), "{subtype}");
        }
    }
    let s = resolve_stack(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(soldier)],
        Payment::tap(&swamps),
    ));
    let demons = tokens_named(&s, P0, "Vampire Demon");
    assert_eq!(demons.len(), 1);
    assert!(s.object(demons[0]).unwrap().tapped);
    assert_eq!(pt(&s, demons[0]), (4, 3));
    assert!(s.has_keyword(demons[0], Keyword::Flying));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Don Andres makes the creatures you stole bigger Pirates with menace and
/// deathtouch; not your own, nor the opponent's.
#[test]
fn don_andres_favors_stolen_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DON_ANDRES_THE_RENEGADE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .hand(P0, &[ACT_OF_TREASON])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let cub = bf(&s, P1, &BEAR_CUB);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let don = bf(&s, P0, &DON_ANDRES_THE_RENEGADE);
    let s = play(&s, P0, &ACT_OF_TREASON, vec![Target::Object(giant)]);
    assert_eq!(pt(&s, giant), (5, 5));
    assert!(s.has_keyword(giant, Keyword::Menace));
    assert!(s.has_keyword(giant, Keyword::Deathtouch));
    let now = s.characteristics(giant).unwrap();
    assert!(now.has_subtype("Pirate") && now.has_subtype("Giant"));
    assert_eq!(pt(&s, cub), (2, 2));
    assert_eq!(pt(&s, bears), (2, 2));
    assert_eq!(pt(&s, don), (4, 3));
}

/// Don Andres makes two tapped Treasures as you cast a noncreature spell
/// you don't own: not a creature spell, nor one of your own.
#[test]
fn don_andres_pays_for_stolen_spells() {
    // Laughing Jasper Flint lets you cast the opponent's top two cards (two
    // outlaws).
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[DON_ANDRES_THE_RENEGADE, LAUGHING_JASPER_FLINT])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FOREST])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS]),
        P0,
    );
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bolt = |s: &GameState, card: ObjectId, land: ObjectId| {
        let s = cast_from(s, P0, card, vec![Target::Player(P1)], Payment::tap(&[land])).unwrap();
        resolve_stack(&s)
    };
    let mine = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = bolt(&s, mine, mountains[0]);
    assert!(tokens_named(&s, P0, "Treasure").is_empty(), "your own");
    let theirs = exiled(&s, &LIGHTNING_BOLT);
    let s = bolt(&s, theirs, mountains[1]);
    assert_eq!(s.player(P1).life, 14);
    let treasures = tokens_named(&s, P0, "Treasure");
    assert_eq!(treasures.len(), 2);
    for t in &treasures {
        assert!(s.object(*t).unwrap().tapped);
    }
}

/// Hakbal has each of your Merfolk explore, one after the other.
#[test]
fn hakbal_has_each_merfolk_explore() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HAKBAL_OF_THE_SURGING_SOUL, SWORN_GUARDIAN, HILL_GIANT],
        )
        .battlefield(P1, &[HEADWATER_SENTRIES])
        .library(P0, &[GRIZZLY_BEARS, FOREST, SWAMP])
        .build();
    let ours = [HAKBAL_OF_THE_SURGING_SOUL, SWORN_GUARDIAN, HILL_GIANT].map(|c| bf(&s, P0, &c));
    let s = resolve_top(&to_combat_trigger(&s));
    let s = choose(&s, P0, vec![ours[0]]);
    // The first reveals the Bears: a counter, and the Bears to the graveyard.
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    // The second reveals the Forest.
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    let counters = ours.map(|id| plus_ones(&s, id));
    assert_eq!(counters[0] + counters[1], 1);
    assert_eq!(counters[2], 0, "not a Merfolk");
}

/// Hakbal's attack puts a land onto the battlefield, or else draws.
#[test]
fn hakbal_puts_a_land_or_draws() {
    let start = |hand: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HAKBAL_OF_THE_SURGING_SOUL])
            .hand(P0, hand)
            .library(P0, &[SWAMP])
            .build();
        let hakbal = bf(&s, P0, &HAKBAL_OF_THE_SURGING_SOUL);
        resolve_top(&attack(&s, P0, &[hakbal], P1))
    };
    let s = start(&[FOREST, GRIZZLY_BEARS]);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let put = choose(&s, P0, vec![forest]);
    assert!(put.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(put.player(P0).library.len(), 1, "no draw");
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
    assert!(kept.find_in_hand(P0, &SWAMP).is_some(), "drew");
    let s = start(&[GRIZZLY_BEARS]);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &SWAMP).is_some(), "no land to put");
}

/// Order of Sacred Dusk can be convoked.
#[test]
fn order_of_sacred_dusk_convoked() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEENS_BAY_SOLDIER, GRIZZLY_BEARS])
        .hand(P0, &[ORDER_OF_SACRED_DUSK])
        .mana(P0, ManaType::White, 6)
        .build();
    let card = s.find_in_hand(P0, &ORDER_OF_SACRED_DUSK).unwrap();
    let convoke = vec![bf(&s, P0, &QUEENS_BAY_SOLDIER), bf(&s, P0, &GRIZZLY_BEARS)];
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let paid = Payment {
        additional: vec![AdditionalCost::Convoke(convoke.clone())],
        ..Payment::from_pool()
    };
    // The black Soldier pays {B}, the Bears {1}.
    let s = resolve_top(&cast_from(&s, P0, card, vec![], paid).unwrap());
    let order = bf(&s, P0, &ORDER_OF_SACRED_DUSK);
    for keyword in [Keyword::Flying, Keyword::Lifelink, Keyword::Haste] {
        assert!(s.has_keyword(order, keyword));
    }
    assert!(convoke.iter().all(|id| s.object(*id).unwrap().tapped));
}

/// Order of Sacred Dusk's exalted, and the one each other Vampire of yours
/// has, trigger separately for a creature attacking alone.
#[test]
fn order_of_sacred_dusk_and_its_vampires_exalt() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[ORDER_OF_SACRED_DUSK, QUEENS_BAY_SOLDIER, GRIZZLY_BEARS],
        )
        .build();
    let soldier = bf(&s, P0, &QUEENS_BAY_SOLDIER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let alone = attack(&s, P0, &[bears], P1);
    assert_eq!(alone.stack.len(), 2, "the Order's and the Soldier's");
    assert_eq!(pt(&resolve_stack(&alone), bears), (4, 4));
    let together = attack(&s, P0, &[bears, soldier], P1);
    assert!(together.stack.is_empty());
}

/// Pantlaza discovers its toughness as it enters; having discovered, it
/// doesn't trigger again that turn.
#[test]
fn pantlaza_discovers_once_each_turn() {
    let s = Scenario::new()
        .hand(P0, &[PANTLAZA_SUN_FAVORED, NEST_ROBBER])
        .library(P0, &[FOREST, SERRA_ANGEL, HEADWATER_SENTRIES, SWAMP])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&play(&s, P0, &PANTLAZA_SUN_FAVORED, vec![]));

    let yes = option(&s, P0, 1);
    assert_eq!(discovered(&yes), "Headwater Sentries", "discover 4");
    let yes = option(&yes, P0, 0);
    assert!(yes.find_in_hand(P0, &HEADWATER_SENTRIES).is_some());
    let yes = play(&yes, P0, &NEST_ROBBER, vec![]);
    assert!(yes.stack.is_empty() && yes.pending.is_none());

    // Declining doesn't use it up: Nest Robber's toughness is 1.
    let no = option(&s, P0, 0);
    let no = resolve_top(&play(&no, P0, &NEST_ROBBER, vec![]));
    let no = option(&no, P0, 1);
    assert!(no.pending.is_none(), "nothing with mana value 1 or less");
    assert_eq!(no.player(P0).library.len(), 4);
}

/// Pantlaza uses the toughness of a Dinosaur that left as it last existed,
/// and ignores what isn't a Dinosaur of yours.
#[test]
fn pantlaza_counts_a_dinosaur_that_died() {
    let s = Scenario::new()
        .battlefield(P0, &[PANTLAZA_SUN_FAVORED])
        .hand(P0, &[NEST_ROBBER, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .library(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty(), "a Bear");
    let s = play(&s, P0, &NEST_ROBBER, vec![]);
    let robber = bf(&s, P0, &NEST_ROBBER);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(robber)]);
    assert!(s.find_in_graveyard(P0, &NEST_ROBBER).is_some());
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(discovered(&s), "Savannah Lions", "discover 1");
}

/// Singer of Swift Rivers flashes in to shield another creature of yours.
#[test]
fn singer_of_swift_rivers_shields_another_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SINGER_OF_SWIFT_RIVERS])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &SINGER_OF_SWIFT_RIVERS, vec![]);
    let singer = bf(&s, P0, &SINGER_OF_SWIFT_RIVERS);
    for wrong in [singer, giant] {
        assert!(try_targets(&s, vec![Target::Object(wrong)]).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let shields = |s: &GameState| s.object(bears).unwrap().counter(&CounterKind::shield());
    assert_eq!(shields(&s), 1);
    let s = play(&s, P1, &MURDER, vec![Target::Object(bears)]);
    assert!(s.object(bears).unwrap().is_on_battlefield());
    assert_eq!(shields(&s), 0);
}

/// Singer of Swift Rivers lets you cast Merfolk spells, and only those, as
/// though they had flash.
#[test]
fn singer_of_swift_rivers_gives_merfolk_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SINGER_OF_SWIFT_RIVERS])
        .hand(P0, &[HEADWATER_SENTRIES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let try_it = |card: &OracleId| {
        let id = s.find_in_hand(P0, card).unwrap();
        cast_from(&s, P0, id, vec![], Payment::from_pool())
    };
    assert!(try_it(&GRIZZLY_BEARS).is_err());
    let s = resolve_top(&try_it(&HEADWATER_SENTRIES).unwrap());
    assert!(s.find_on_battlefield(P0, &HEADWATER_SENTRIES).is_some());
}

/// Tetzin mills three as it or another double-faced artifact of yours
/// enters, and you may keep an artifact card.
#[test]
fn tetzin_mills_for_double_faced_artifacts() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                TETZIN_GNOME_CHAMPION_THE_GOLDEN_GEAR_COLOSSUS,
                SOL_RING,
                SUNBIRD_STANDARD_SUNBIRD_EFFIGY,
            ],
        )
        .library(
            P0,
            &[MEMNITE, GRIZZLY_BEARS, FOREST, ORNITHOPTER, SWAMP, SWAMP],
        )
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&play(
        &s,
        P0,
        &TETZIN_GNOME_CHAMPION_THE_GOLDEN_GEAR_COLOSSUS,
        vec![],
    ));
    let memnite = s.find_in_graveyard(P0, &MEMNITE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![memnite]);
    assert!(s.find_in_hand(P0, &MEMNITE).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);

    let s = play(&s, P0, &SOL_RING, vec![]);
    assert!(s.stack.is_empty(), "one face");
    let s = play(&s, P0, &SUNBIRD_STANDARD_SUNBIRD_EFFIGY, vec![]);
    let s = choose(&resolve_top(&s), P0, vec![]);
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some(), "declined");
    assert!(s.player(P0).library.is_empty());
}

/// Tetzin crafts with six artifacts, from the battlefield and the graveyard;
/// The Golden-Gear Colossus transforms another double-faced artifact and
/// makes two Gnomes as it enters and as it attacks.
#[test]
fn tetzin_crafts_the_golden_gear_colossus() {
    let s = Scenario::new()
        .battlefield(P0, &[TETZIN_GNOME_CHAMPION_THE_GOLDEN_GEAR_COLOSSUS])
        .battlefield(P0, &[SOL_RING, SOL_RING, MEMNITE, GRIZZLY_BEARS])
        .battlefield(P0, &[CLAY_FIRED_BRICKS_COSMIUM_KILN])
        .graveyard(P0, &[SOL_RING, SOL_RING, ORNITHOPTER])
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let tetzin = bf(&s, P0, &TETZIN_GNOME_CHAMPION_THE_GOLDEN_GEAR_COLOSSUS);
    let bricks = bf(&s, P0, &CLAY_FIRED_BRICKS_COSMIUM_KILN);
    let mut materials = s.find_all_on_battlefield(P0, &SOL_RING);
    materials.push(bf(&s, P0, &MEMNITE));
    materials.extend(s.player(P0).graveyard.iter().copied());
    assert_eq!(materials.len(), 6);
    assert!(try_craft(&s, P0, tetzin, &materials[..5]).is_err());
    let mut with_bears = materials[..5].to_vec();
    with_bears.push(bf(&s, P0, &GRIZZLY_BEARS));
    assert!(try_craft(&s, P0, tetzin, &with_bears).is_err());
    let s = craft(&s, P0, tetzin, &materials);
    let colossus = bf(&s, P0, &TETZIN_GNOME_CHAMPION_THE_GOLDEN_GEAR_COLOSSUS);
    assert_eq!(face_name(&s, colossus), "The Golden-Gear Colossus");
    assert!(try_targets(&s, vec![Target::Object(colossus)]).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bricks)]));
    assert_eq!(face_name(&s, bricks), "Cosmium Kiln");
    assert_eq!(tokens_named(&s, P0, "Gnome").len(), 2);

    // Attacking, with no target chosen.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[TETZIN_GNOME_CHAMPION_THE_GOLDEN_GEAR_COLOSSUS])
        .battlefield(P0, &[CLAY_FIRED_BRICKS_COSMIUM_KILN])
        .build();
    let colossus = bf(&s, P0, &TETZIN_GNOME_CHAMPION_THE_GOLDEN_GEAR_COLOSSUS);
    let s = attack(&s, P0, &[colossus], P1);
    assert!(!s.object(colossus).unwrap().tapped, "vigilance");
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(tokens_named(&s, P0, "Gnome").len(), 2);
    let bricks = bf(&s, P0, &CLAY_FIRED_BRICKS_COSMIUM_KILN);
    assert_eq!(face_name(&s, bricks), "Clay-Fired Bricks");
}

/// Xavier Sal removes a counter, of any kind, from another permanent of
/// yours to populate, at sorcery speed.
#[test]
fn xavier_sal_populates() {
    let s = Scenario::new()
        .battlefield(P0, &[XAVIER_SAL_INFESTED_CAPTAIN, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(
            P0,
            &XAVIER_SAL_INFESTED_CAPTAIN,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .counters(P0, &SOL_RING, CounterKind::Named("charge".into()), 2)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let xavier = bf(&s, P0, &XAVIER_SAL_INFESTED_CAPTAIN);
    let ring = bf(&s, P0, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, xavier, "Populate");
    let charge = CounterKind::Named("charge".into());
    let populate = |s: &GameState, from: ObjectId, kind: CounterKind| {
        let payment = Payment {
            additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(from, kind, 1)])],
            ..Payment::from_pool()
        };
        activate(s, P0, xavier, i, vec![], payment)
    };
    assert!(
        populate(&s, xavier, CounterKind::PlusOnePlusOne).is_err(),
        "another"
    );
    assert!(
        populate(&s, bears, CounterKind::PlusOnePlusOne).is_err(),
        "one you control"
    );
    let s = resolve_top(&populate(&s, ring, charge.clone()).unwrap());
    let soldiers = tokens_named(&s, P0, "Soldier");
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![soldiers[0]])
    } else {
        s
    };
    assert_eq!(tokens_named(&s, P0, "Soldier").len(), 3);
    assert_eq!(s.object(ring).unwrap().counter(&charge), 1);
}

/// Both of Xavier Sal's abilities are refused outside your main phase.
#[test]
fn xavier_sal_keeps_sorcery_timing() {
    let payments = |s: &GameState| {
        let ring = bf(s, P0, &SOL_RING);
        let charge = CounterKind::Named("charge".into());
        [
            Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                    ring, charge, 1,
                )])],
                ..Payment::from_pool()
            },
            sacrificing(bf(s, P0, &GRIZZLY_BEARS)),
        ]
    };
    for (step, allowed) in [(Step::PrecombatMain, true), (Step::Upkeep, false)] {
        let s = Scenario::new()
            .step(step)
            .battlefield(P0, &[XAVIER_SAL_INFESTED_CAPTAIN, SOL_RING, GRIZZLY_BEARS])
            .counters(P0, &SOL_RING, CounterKind::Named("charge".into()), 1)
            .build();
        let xavier = bf(&s, P0, &XAVIER_SAL_INFESTED_CAPTAIN);
        for (text, payment) in ["Populate", "Proliferate"].into_iter().zip(payments(&s)) {
            let i = ability_index(&s, xavier, text);
            let done = activate(&s, P0, xavier, i, vec![], payment);
            assert_eq!(done.is_ok(), allowed, "{text}");
        }
    }
}

/// Xavier Sal sacrifices another creature to proliferate.
#[test]
fn xavier_sal_proliferates() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[XAVIER_SAL_INFESTED_CAPTAIN, GRIZZLY_BEARS, HILL_GIANT],
        )
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let xavier = bf(&s, P0, &XAVIER_SAL_INFESTED_CAPTAIN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, xavier, "Proliferate");
    assert!(
        activate(&s, P0, xavier, i, vec![], sacrificing(xavier)).is_err(),
        "another"
    );
    let s = resolve_top(&activate(&s, P0, xavier, i, vec![], sacrificing(bears)).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert_eq!(plus_ones(&s, giant), 2);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Xolatoyac floods a land: an Island in addition to its types while the
/// counter is there, even once Xolatoyac has left (ruling).
#[test]
fn xolatoyac_floods_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[XOLATOYAC_THE_SMILING_FLOOD, MURDER])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = play(&s, P0, &XOLATOYAC_THE_SMILING_FLOOD, vec![]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(mountain)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let types = |s: &GameState| {
        let now = s.characteristics(mountain).unwrap();
        (now.has_subtype("Mountain"), now.has_subtype("Island"))
    };
    assert_eq!(types(&s), (true, true));
    assert_eq!(
        s.object(mountain)
            .unwrap()
            .counter(&CounterKind::Named("flood".into())),
        1
    );
    let mana_abilities = s
        .abilities_of(mountain)
        .iter()
        .filter(|a| a.is_mana_ability())
        .count();
    assert_eq!(mana_abilities, 2, "{{R}} and {{U}}");
    let xolatoyac = bf(&s, P0, &XOLATOYAC_THE_SMILING_FLOOD);
    let s = play(&s, P0, &MURDER, vec![Target::Object(xolatoyac)]);
    assert_eq!(types(&s), (true, true));
}

/// The flood ends with its counter; at your end step your permanents with
/// counters untap, and only those.
#[test]
fn xolatoyac_untaps_what_has_counters() {
    let flood = CounterKind::Named("flood".into());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[XOLATOYAC_THE_SMILING_FLOOD])
        .battlefield_tapped(P0, &[MOUNTAIN, SWAMP, SOL_RING])
        .battlefield_tapped(P1, &[FOREST])
        .counters(P0, &SOL_RING, CounterKind::Named("charge".into()), 1)
        .counters(P1, &FOREST, CounterKind::Named("charge".into()), 1)
        .battlefield(P0, &[XAVIER_SAL_INFESTED_CAPTAIN])
        .build();
    let xolatoyac = bf(&s, P0, &XOLATOYAC_THE_SMILING_FLOOD);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = attack(&s, P0, &[xolatoyac], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mountain)]));

    let main = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let xavier = bf(&main, P0, &XAVIER_SAL_INFESTED_CAPTAIN);
    let populate = ability_index(&main, xavier, "Populate");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            mountain,
            flood.clone(),
            1,
        )])],
        ..Payment::from_pool()
    };
    let dry = activate(&main, P0, xavier, populate, vec![], payment).unwrap();
    let now = dry.characteristics(mountain).unwrap();
    assert!(now.has_subtype("Mountain") && !now.has_subtype("Island"));

    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let tapped = |p: PlayerId, c: &OracleId| s.object(bf(&s, p, c)).unwrap().tapped;
    assert!(!tapped(P0, &MOUNTAIN));
    assert!(!tapped(P0, &SOL_RING));
    assert!(tapped(P0, &SWAMP), "no counter");
    assert!(tapped(P0, &XOLATOYAC_THE_SMILING_FLOOD), "no counter");
    assert!(tapped(P1, &FOREST), "not yours");
}

/// Pantlaza: with two abilities waiting, discovering with the first leaves
/// nothing to do for the second ("Do this only once each turn", 603.2h).
#[test]
fn pantlaza_discovers_once_for_two_dinosaurs_at_once() {
    let hatch = CardDefinition::instant(OracleId::new("test-hatch"), "test-hatch", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard().subtype("Dinosaur"),
        )),
    );
    let s = Scenario::new()
        .battlefield(P0, &[PANTLAZA_SUN_FAVORED])
        .graveyard(P0, &[NEST_ROBBER, NEST_ROBBER])
        .card_in_hand(P0, hatch)
        .library(P0, &[SAVANNAH_LIONS, SAVANNAH_LIONS, SAVANNAH_LIONS])
        .build();
    let s = play(&s, P0, &OracleId::new("test-hatch"), vec![]);
    assert_eq!(s.stack.len(), 2);
    let s = option(&option(&resolve_top(&s), P0, 1), P0, 0);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Wayta's fight between `mine` and `other` (`theirs`: the opponent's),
/// paid with `green` mana.
fn wayta_fight(
    s: Scenario,
    mine: &OracleId,
    (owner, other): (PlayerId, &OracleId),
    green: u32,
) -> Result<GameState, InvalidAction> {
    let s = s.mana(P0, ManaType::Green, green).build();
    let targets = vec![
        Target::Object(bf(&s, P0, mine)),
        Target::Object(bf(&s, owner, other)),
    ];
    use_ability(&s, P0, &WAYTA_TRAINER_PRODIGY, "fights", targets)
}

/// Wayta: "This ability costs {2} less to activate if it targets two
/// creatures you control."
#[test]
fn wayta_fights_for_less_between_your_creatures() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[WAYTA_TRAINER_PRODIGY, GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL])
    };
    let bears = &GRIZZLY_BEARS;
    let s = wayta_fight(setup(), bears, (P0, &HILL_GIANT), 1).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, bears).is_some());
    assert_eq!(s.object(bf(&s, P0, &HILL_GIANT)).unwrap().damage, 2);
    assert!(wayta_fight(setup(), bears, (P0, &HILL_GIANT), 0).is_err());
    assert!(wayta_fight(setup(), bears, (P1, &SERRA_ANGEL), 2).is_err());
    let s = wayta_fight(setup(), bears, (P1, &SERRA_ANGEL), 3).unwrap();
    assert_eq!(
        resolve_top(&s)
            .object(bf(&s, P1, &SERRA_ANGEL))
            .unwrap()
            .damage,
        2
    );
    assert!(
        wayta_fight(setup(), bears, (P0, bears), 3).is_err(),
        "another target creature"
    );
    // The first target is yours.
    let s = setup().mana(P0, ManaType::Green, 3).build();
    let targets = vec![
        Target::Object(bf(&s, P1, &SERRA_ANGEL)),
        Target::Object(bf(&s, P0, bears)),
    ];
    assert!(use_ability(&s, P0, &WAYTA_TRAINER_PRODIGY, "fights", targets).is_err());
}

/// Wayta: a creature of yours being dealt damage makes the abilities it
/// triggers trigger twice (three times with two Waytas), the dying one's
/// too, but not those that trigger on what the damage does.
#[test]
fn wayta_doubles_triggers_on_damage_to_your_creatures() {
    let setup = |more: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[WAYTA_TRAINER_PRODIGY])
            .battlefield(P0, more)
    };
    let raptor = &RIPJAW_RAPTOR;
    // Each draw is one trigger.
    let s = setup(&[RIPJAW_RAPTOR, GRIZZLY_BEARS]);
    let s = resolve_top(&wayta_fight(s, &GRIZZLY_BEARS, (P0, raptor), 1).unwrap());
    assert_eq!(s.stack.len(), 2);
    // Killed by the damage, all the same.
    let s = setup(&[RIPJAW_RAPTOR, WORLDSPINE_WURM]);
    let s = resolve_top(&wayta_fight(s, &WORLDSPINE_WURM, (P0, raptor), 1).unwrap());
    assert!(s.find_in_graveyard(P0, raptor).is_some());
    assert_eq!(s.stack.len(), 2);
    // Any creature you control, not only the one with the ability: the
    // creature with Spirit Link damages yours, not theirs.
    for (owner, triggers) in [(P0, 2), (P1, 1)] {
        let s = setup(&[HILL_GIANT])
            .attached(P0, &SPIRIT_LINK, P0, &HILL_GIANT)
            .battlefield(owner, &[SERRA_ANGEL]);
        let s = resolve_top(&wayta_fight(s, &HILL_GIANT, (owner, &SERRA_ANGEL), 3).unwrap());
        assert_eq!(s.stack.len(), triggers);
    }
    // An opponent's ability isn't doubled.
    let s = setup(&[HILL_GIANT]).battlefield(P1, &[RIPJAW_RAPTOR]);
    let s = resolve_top(&wayta_fight(s, &HILL_GIANT, (P1, raptor), 3).unwrap());
    assert_eq!(s.stack.len(), 1);
    // The life gained isn't the damage.
    let s = setup(&[CHILD_OF_NIGHT, AJANIS_PRIDEMATE, HILL_GIANT]);
    let s = resolve_top(&wayta_fight(s, &CHILD_OF_NIGHT, (P0, &HILL_GIANT), 1).unwrap());
    assert_eq!((s.player(P0).life, s.stack.len()), (22, 1));
}

/// Two Waytas: three times.
#[test]
fn wayta_twice_triggers_three_times() {
    let doubling = cards::card(&WAYTA_TRAINER_PRODIGY).unwrap().abilities;
    let second = CardDefinition::artifact(OracleId::new("test-wayta"), "Wayta Again", "{1}")
        .with_ability(doubling.last().unwrap().clone());
    let s = Scenario::new()
        .battlefield(P0, &[WAYTA_TRAINER_PRODIGY, RIPJAW_RAPTOR, GRIZZLY_BEARS])
        .permanent(P0, second);
    let s = wayta_fight(s, &GRIZZLY_BEARS, (P0, &RIPJAW_RAPTOR), 1).unwrap();
    assert_eq!(resolve_top(&s).stack.len(), 3);
}

/// Hakbal: you choose the order in which your Merfolk explore (701.44d).
#[test]
fn hakbal_explores_in_the_order_you_choose() {
    let s = Scenario::new()
        .battlefield(P0, &[HAKBAL_OF_THE_SURGING_SOUL, SWORN_GUARDIAN])
        .library(P0, &[GRIZZLY_BEARS, FOREST, SWAMP])
        .build();
    let ours = [HAKBAL_OF_THE_SURGING_SOUL, SWORN_GUARDIAN].map(|c| bf(&s, P0, &c));
    let s = resolve_top(&to_combat_trigger(&s));
    for first in ours {
        let s = choose(&s, P0, vec![first]);
        assert_eq!(plus_ones(&s, first), 1, "the Bears were revealed for it");
    }
}
