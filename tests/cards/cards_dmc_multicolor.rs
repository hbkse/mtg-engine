//! Behaviour tests for the multicolor cards of Dominaria United Commander
//! (DMC), the ones whose home set is PLST included.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The permanents `player` controls with this name.
fn called(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| {
            o.controller == player
                && s.characteristics(o.id)
                    .is_some_and(|c| c.name.trim_end_matches(" Token") == name)
        })
        .map(|o| o.id)
        .collect()
}

/// From P0's declare attackers step, attacks with everything it controls
/// among `cards`, and runs to the combat damage step's first priority.
fn swing(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

fn refused(s: &GameState, player: PlayerId, objects: Vec<ObjectId>) -> bool {
    let action = GameAction::ChooseObjects { player, objects };
    apply(s, action, &ApplyFlags::NONE).is_err()
}

/// Ayesha Tanaka: any number of artifact cards with mana value up to her
/// power, tapped; and unblockable against three artifacts.
#[test]
fn ayesha_tanaka_finds_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[AYESHA_TANAKA_ARMORER])
        .library(P0, &[ORNITHOPTER, SOL_RING, MASTICORE, FOREST, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &AYESHA_TANAKA_ARMORER)], P1));
    let top = s.player(P0).library.clone();
    assert!(refused(&s, P0, vec![top[2]]));
    assert!(refused(&s, P0, vec![top[3]]));
    let s = choose(&s, P0, vec![top[0], top[1]]);
    assert!(s.object(bf(&s, P0, &ORNITHOPTER)).unwrap().tapped);
    assert!(s.object(bf(&s, P0, &SOL_RING)).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        s.player(P0).library.first(),
        find_in_library(&s, P0, &HILL_GIANT).as_ref()
    );
    let against = |artifacts: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[AYESHA_TANAKA_ARMORER])
            .battlefield(P1, &[HILL_GIANT])
            .battlefield(P1, &vec![SOL_RING; artifacts])
            .build();
        s.cant_be_blocked(bf(&s, P0, &AYESHA_TANAKA_ARMORER))
    };
    assert!(against(3) && !against(2));
}

/// Bladewing: a Zombie Knight for each creature card in the graveyard as the
/// trigger resolves, one that died in the same combat included.
#[test]
fn bladewing_raises_knights() {
    let s = Scenario::new()
        .battlefield(P0, &[BLADEWING_DEATHLESS_TYRANT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[SERRA_ANGEL, SHOCK])
        .graveyard(P1, &[SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let (dragon, bears) = (
        bf(&s, P0, &BLADEWING_DEATHLESS_TYRANT),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let s = to_declare_blockers(&attack(&s, P0, &[dragon, bears], P1));
    let s = block(&s, P1, bf(&s, P1, &HILL_GIANT), bears);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = resolve_stack(&s);
    let knights = called(&s, P0, "Zombie Knight");
    assert_eq!(knights.len(), 2);
    assert!(s.has_keyword(knights[0], Keyword::Menace));
}

/// Cadric: {1} for a hasty token copy of a legend that enters, which the
/// legend rule ignores, sacrificed at the next end step.
#[test]
fn cadric_copies_legends() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CADRIC_SOUL_KINDLER])
        .hand(P0, &[ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA])
        .build();
    let asked = resolve_top(&play(&s, P0, &ISAMARU_HOUND_OF_KONDA, vec![]));
    let no = pay(&asked, P0, None);
    assert_eq!(called(&no, P0, "Isamaru, Hound of Konda").len(), 1);
    let s = pay(&asked, P0, Some(Payment::from_pool()));
    let dogs = called(&s, P0, "Isamaru, Hound of Konda");
    assert_eq!(dogs.len(), 2);
    assert!(
        s.stack.is_empty() && s.pending.is_none(),
        "a token triggers nothing"
    );
    let is_token = |s: &GameState, id: ObjectId| s.object(id).unwrap().card.is_token;
    let token = *dogs.iter().find(|d| is_token(&s, **d)).unwrap();
    assert!(s.has_keyword(token, Keyword::Haste));
    // A second card: the rule applies to the two nontoken ones only.
    let two = play(&s, P0, &ISAMARU_HOUND_OF_KONDA, vec![]);
    assert!(matches!(two.pending, Some(Decision::LegendRule { .. })));
    assert!(refused(&two, P0, vec![token]));
    let end = through_end_step(&s);
    let dogs = called(&end, P0, "Isamaru, Hound of Konda");
    assert_eq!(dogs.len(), 1);
    assert!(!is_token(&end, dogs[0]));
}

fn dihada(loyalty: u32) -> Scenario {
    Scenario::new()
        .battlefield(P0, &[DIHADA_BINDER_OF_WILLS, ISAMARU_HOUND_OF_KONDA])
        .counters(P0, &DIHADA_BINDER_OF_WILLS, CounterKind::Loyalty, loyalty)
        .battlefield(P1, &[HILL_GIANT, SOL_RING, FOREST])
        .unknown_library(P1, 3)
}

/// Dihada +2: until your next turn.
#[test]
fn dihada_binds_a_legend() {
    let s = dihada(0).build();
    let dog = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let plus = |t| use_ability(&s, P0, &DIHADA_BINDER_OF_WILLS, "+2", t);
    assert!(plus(vec![giant]).is_err());
    assert!(plus(vec![]).is_ok());
    let s = resolve_top(&plus(vec![Target::Object(dog)]).unwrap());
    let has = |s: &GameState| {
        [
            Keyword::Vigilance,
            Keyword::Lifelink,
            Keyword::Indestructible,
        ]
        .iter()
        .filter(|k| s.has_keyword(dog, **k))
        .count()
    };
    assert_eq!(has(&s), 3);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(has(&s), 3);
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert_eq!(has(&s), 0);
}

/// Dihada −3: any number of the legendary cards, a Treasure for each other.
#[test]
fn dihada_reveals_four() {
    let s = dihada(0)
        .library(
            P0,
            &[ISAMARU_HOUND_OF_KONDA, KARAKAS, SHOCK, FOREST, HILL_GIANT],
        )
        .build();
    let s = resolve_top(&use_ability(&s, P0, &DIHADA_BINDER_OF_WILLS, "−3", vec![]).unwrap());
    let top = s.player(P0).library.clone();
    assert!(refused(&s, P0, vec![top[2]]));
    let one = choose(&s, P0, vec![top[0]]);
    assert_eq!(called(&one, P0, "Treasure").len(), 3);
    assert_eq!(one.player(P0).graveyard.len(), 3);
    assert_eq!(
        (one.player(P0).hand.len(), one.player(P0).library.len()),
        (1, 1)
    );
    let none = choose(&s, P0, vec![]);
    assert_eq!(called(&none, P0, "Treasure").len(), 4);
}

/// Dihada −11: every nonland permanent, untapped and hasty, until end of
/// turn.
#[test]
fn dihada_takes_everything() {
    let s = dihada(6).battlefield_tapped(P1, &[SERRA_ANGEL]).build();
    let s = resolve_top(&use_ability(&s, P0, &DIHADA_BINDER_OF_WILLS, "−11", vec![]).unwrap());
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(!s.object(angel).unwrap().tapped && s.has_keyword(angel, Keyword::Haste));
    bf(&s, P0, &SOL_RING);
    bf(&s, P1, &FOREST);
    let s = advance_until(&s, |s| s.turn.number == 2);
    bf(&s, P1, &SERRA_ANGEL);
    assert!(!s.has_keyword(angel, Keyword::Haste));
}

/// General Marhault Elsdragon: +3/+3 for each blocker, once.
#[test]
fn marhault_elsdragon_likes_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[GENERAL_MARHAULT_ELSDRAGON, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[ORNITHOPTER, WAR_MAMMOTH])
        .step(Step::DeclareAttackers)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let blockers = s.permanents_controlled_by(P1);
    let s = to_declare_blockers(&attack(&s, P0, &[bears, giant], P1));
    let s = try_declare_blocks(&s, P1, &[(blockers[0], bears), (blockers[1], bears)]).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((pt(&s, bears), pt(&s, giant)), ((8, 8), (3, 3)));
}

/// Hazezon: Deserts from the graveyard, two Sand Warriors for each, and
/// desertwalk.
#[test]
fn hazezon_walks_the_desert() {
    let s = Scenario::new()
        .battlefield(P0, &[HAZEZON_SHAPER_OF_SAND])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[DESERT, FOREST])
        .build();
    let hazezon = bf(&s, P0, &HAZEZON_SHAPER_OF_SAND);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(!s.cant_be_blocked_by(hazezon, giant));
    let from_graveyard = |card: &OracleId| {
        let land = s.find_in_graveyard(P0, card).unwrap();
        apply(
            &s,
            GameAction::play_land(P0, land).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(from_graveyard(&FOREST).is_err());
    let s = resolve_top(&from_graveyard(&DESERT).unwrap());
    let warriors = called(&s, P0, "Sand Warrior");
    assert_eq!(warriors.len(), 2);
    assert_eq!(s.characteristics(warriors[0]).unwrap().colors.len(), 3);
    let walk = Scenario::new()
        .battlefield(P0, &[HAZEZON_SHAPER_OF_SAND])
        .battlefield(P1, &[HILL_GIANT, DESERT])
        .step(Step::DeclareAttackers)
        .build();
    let hazezon = bf(&walk, P0, &HAZEZON_SHAPER_OF_SAND);
    let at_blocks = to_declare_blockers(&attack(&walk, P0, &[hazezon], P1));
    let giant = bf(&walk, P1, &HILL_GIANT);
    assert!(
        !matches!(at_blocks.pending, Some(Decision::DeclareBlockers { .. }))
            || try_declare_blocks(&at_blocks, P1, &[(giant, hazezon)]).is_err()
    );
}

#[test]
fn iridian_maelstrom_spares_five_colors() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[IRIDIAN_MAELSTROM])
        .battlefield(P0, &[FUSION_ELEMENTAL, ORNITHOPTER, WATCHWOLF, SOL_RING])
        .battlefield(P1, &[FALLAJI_WAYFARER, GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &IRIDIAN_MAELSTROM, vec![]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
    bf(&s, P0, &FUSION_ELEMENTAL);
    bf(&s, P1, &FALLAJI_WAYFARER);
}

/// Jasmine Boreal's mana casts creature spells with no abilities, given
/// ones (convoke here) counted.
#[test]
fn jasmine_boreal_pays_for_vanilla_creatures() {
    let board = |granting: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[JASMINE_BOREAL_OF_THE_SEVEN])
            .hand(
                P0,
                &[GRIZZLY_BEARS, LLANOWAR_ELVES, WATCHWOLF, GIANT_GROWTH],
            );
        let theater = DAZZLING_THEATER_PROP_ROOM;
        if granting {
            s.battlefield(P0, std::slice::from_ref(&theater))
                .unlocked(P0, &theater, &[SplitHalf::Left])
                .build()
        } else {
            s.build()
        }
    };
    let s = board(false);
    let with = |s: &GameState, card: &OracleId, t| {
        try_cast(
            s,
            P0,
            card,
            t,
            Payment::tap(&[bf(s, P0, &JASMINE_BOREAL_OF_THE_SEVEN)]),
        )
        .is_ok()
    };
    assert!(with(&s, &WATCHWOLF, vec![]));
    assert!(!with(&s, &LLANOWAR_ELVES, vec![]));
    let jasmine = Target::Object(bf(&s, P0, &JASMINE_BOREAL_OF_THE_SEVEN));
    assert!(!with(&s, &GIANT_GROWTH, vec![jasmine]));
    assert!(!with(&board(true), &WATCHWOLF, vec![]));
}

/// Your creatures with no abilities can't be blocked by ones with them.
#[test]
fn jasmine_boreal_guides_vanilla_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[JASMINE_BOREAL_OF_THE_SEVEN, GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let (jasmine, bears) = (
        bf(&s, P0, &JASMINE_BOREAL_OF_THE_SEVEN),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let (elves, giant) = (bf(&s, P1, &LLANOWAR_ELVES), bf(&s, P1, &HILL_GIANT));
    let s = to_declare_blockers(&attack(&s, P0, &[jasmine, bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(elves, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears), (elves, jasmine)]).is_ok());
}

/// Jedit Ojanen: {G} for a Cat Warrior as he or another legendary creature
/// of yours enters.
#[test]
fn jedit_ojanen_hires_cats() {
    let s = plenty(Scenario::new(), P0)
        .hand(
            P0,
            &[
                JEDIT_OJANEN_MERCENARY,
                ISAMARU_HOUND_OF_KONDA,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let paid = |s: &GameState| pay(&resolve_top(s), P0, Some(Payment::from_pool()));
    let s = paid(&play(&s, P0, &JEDIT_OJANEN_MERCENARY, vec![]));
    let s = paid(&play(&s, P0, &ISAMARU_HOUND_OF_KONDA, vec![]));
    let cats = called(&s, P0, "Cat Warrior");
    assert_eq!(cats.len(), 2);
    assert!(s.has_keyword(cats[0], Keyword::Forestwalk));
    assert!(play(&s, P0, &GRIZZLY_BEARS, vec![]).stack.is_empty());
}

/// Jenson Carthalion: scry 1 for a multicolored spell, an Angel too if it's
/// all colors.
#[test]
fn jenson_carthalion_scries() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[JENSON_CARTHALION_DRUID_EXILE])
        .hand(P0, &[WATCHWOLF, FUSION_ELEMENTAL])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let cast_and_scry = |s: &GameState, card: &OracleId| {
        let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ));
        keep_all(&s)
    };
    let two = cast_and_scry(&s, &WATCHWOLF);
    assert!(called(&two, P0, "Angel").is_empty());
    let five = cast_and_scry(&s, &FUSION_ELEMENTAL);
    let angel = called(&five, P0, "Angel")[0];
    assert!(five.has_keyword(angel, Keyword::Vigilance));
    let s = Scenario::new()
        .battlefield(P0, &[JENSON_CARTHALION_DRUID_EXILE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let jenson = bf(&s, P0, &JENSON_CARTHALION_DRUID_EXILE);
    let s = activate(&s, P0, jenson, 1, vec![], Payment::from_pool()).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Colorless), 0);
    for m in all_colors() {
        assert_eq!(pool.get(m), 1);
    }
}

fn all_colors() -> [ManaType; 5] {
    use ManaType::*;
    [White, Blue, Black, Red, Green]
}

/// Ohabi Caleria: Archers untap in the opponent's untap step, and {2} for a
/// card when one damages a creature.
#[test]
fn ohabi_caleria_leads_archers() {
    let s = Scenario::new()
        .battlefield(P0, &[OHABI_CALERIA, ELVISH_ARCHERS, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .unknown_library(P1, 2)
        .step(Step::DeclareAttackers)
        .build();
    let (archers, bears) = (bf(&s, P0, &ELVISH_ARCHERS), bf(&s, P0, &GRIZZLY_BEARS));
    let blocker = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[archers, bears], P1));
    // First strike: the archers survive.
    let s = block(&s, P1, blocker, archers);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let asked = resolve_top(&s);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = pay(&asked, P0, Some(Payment::tap(&forests)));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(pay(&asked, P0, None).player(P0).hand.is_empty());
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!s.object(bf(&s, P0, &ELVISH_ARCHERS)).unwrap().tapped);
    assert!(s.object(bears).unwrap().tapped);
}

/// Orca grows as others die, and divides its last power among targets.
#[test]
fn orca_divides_its_power() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ORCA_SIEGE_DEMON, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[MURDER, MURDER])
        .build();
    let orca = bf(&s, P0, &ORCA_SIEGE_DEMON);
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = resolve_top(&play(&s, P0, &MURDER, vec![bears]));
    assert_eq!(pt(&s, orca), (6, 6));
    let s = play(&s, P0, &MURDER, vec![Target::Object(orca)]);
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let split = |n: usize| [vec![giant; 3], vec![Target::Player(P1); n]].concat();
    let five = GameAction::ChooseTargets {
        player: P0,
        targets: split(2),
    };
    assert!(apply(&s, five, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, split(3)));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Primeval Spawn leaves: spells with total mana value up to 10 among the
/// top ten, free.
#[test]
fn primeval_spawn_leaves_a_feast() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PRIMEVAL_SPAWN])
        .hand(P0, &[MURDER])
        .library(
            P0,
            &[
                CRAW_WURM, HILL_GIANT, SHOCK, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                FOREST, ISLAND,
            ],
        )
        .build();
    let spawn = bf(&s, P0, &PRIMEVAL_SPAWN);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![Target::Object(spawn)]));
    assert_eq!(s.exile.len(), 10);
    let free_cast =
        |s: &GameState, card: &OracleId, t| cast_from(s, P0, exiled(s, card), t, free());
    let s = free_cast(&s, &CRAW_WURM, vec![]).unwrap();
    let s = free_cast(&s, &HILL_GIANT, vec![]).unwrap();
    assert!(
        free_cast(&s, &SHOCK, vec![Target::Player(P1)]).is_err(),
        "11 in all"
    );
    assert_eq!(s.stack.len(), 2);
}

/// Primeval Spawn is exiled if it would enter without mana having been spent
/// to cast it.
#[test]
fn primeval_spawn_must_be_paid_for() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[OMNISCIENCE])
        .hand(P0, &[PRIMEVAL_SPAWN, REANIMATE])
        .graveyard(P0, &[PRIMEVAL_SPAWN])
        .unknown_library(P0, 12)
        .build();
    let paid = play(&s, P0, &PRIMEVAL_SPAWN, vec![]);
    bf(&paid, P0, &PRIMEVAL_SPAWN);
    let spawn = s.find_in_hand(P0, &PRIMEVAL_SPAWN).unwrap();
    let cheated = resolve_top(&cast_from(&s, P0, spawn, vec![], free()).unwrap());
    exiled(&cheated, &PRIMEVAL_SPAWN);
    assert!(cheated.stack.is_empty(), "it never entered or left");
    let dead = Target::Object(s.find_in_graveyard(P0, &PRIMEVAL_SPAWN).unwrap());
    let raised = play(&s, P0, &REANIMATE, vec![dead]);
    exiled(&raised, &PRIMEVAL_SPAWN);
}

/// A permanent entering as a copy of Primeval Spawn must have been paid for
/// too; a token never is.
#[test]
fn primeval_spawn_copied_must_be_paid_for() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PRIMEVAL_SPAWN])
        .hand(P0, &[CLONE, REANIMATE, CACKLING_COUNTERPART])
        .graveyard(P0, &[CLONE])
        .unknown_library(P0, 12)
        .build();
    let spawn = bf(&s, P0, &PRIMEVAL_SPAWN);
    let copying = |s: &GameState| choose(s, P0, vec![spawn]);
    let spawns = |s: &GameState| called(s, P0, "Primeval Spawn").len();
    assert_eq!(spawns(&copying(&play(&s, P0, &CLONE, vec![]))), 2);
    let dead = Target::Object(s.find_in_graveyard(P0, &CLONE).unwrap());
    let raised = copying(&play(&s, P0, &REANIMATE, vec![dead]));
    exiled(&raised, &CLONE);
    assert_eq!((spawns(&raised), raised.stack.len()), (1, 0));
    let token = play(&s, P0, &CACKLING_COUNTERPART, vec![Target::Object(spawn)]);
    assert_eq!((spawns(&token), token.exile.len()), (1, 0));
}

/// Ramirez DePietro: two Treasures for 2 life; one card for the Pirates'
/// damage together, cast as long as it stays exiled, never a land played.
#[test]
fn ramirez_depietro_plunders() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RAMIREZ_DEPIETRO_PILLAGER])
        .build();
    let s = resolve_top(&play(&s, P0, &RAMIREZ_DEPIETRO_PILLAGER, vec![]));
    assert_eq!(
        (s.player(P0).life, called(&s, P0, "Treasure").len()),
        (18, 2)
    );
    let hit = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[RAMIREZ_DEPIETRO_PILLAGER, PROSPEROUS_PIRATES, GRIZZLY_BEARS],
            )
            .library(P1, &[top, FOREST, FOREST])
            .step(Step::DeclareAttackers)
            .build();
        let attackers = s.permanents_controlled_by(P0);
        let s = swing(&s, &attackers);
        assert_eq!(s.stack.len(), 1);
        let s = advance_until(&resolve_top(&s), |s| s.turn.step == Step::PostcombatMain);
        plenty(Scenario::new(), P0).add_to(&s)
    };
    let s = hit(HILL_GIANT);
    let s = cast_from(
        &s,
        P0,
        exiled(&s, &HILL_GIANT),
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    bf(&resolve_top(&s), P0, &HILL_GIANT);
    let s = hit(ISLAND);
    let play = GameAction::play_land(P0, exiled(&s, &ISLAND)).build();
    assert!(apply(&s, play, &ApplyFlags::NONE).is_err());
}

/// Ramses: other Assassins get +1/+1. With two players his last ability has
/// nothing left to do: his controller has won once the opponent loses.
#[test]
fn ramses_leads_assassins() {
    let s = Scenario::new()
        .battlefield(P0, &[RAMSES_ASSASSIN_LORD, ROYAL_ASSASSIN])
        .life(P1, 2)
        .step(Step::DeclareAttackers)
        .build();
    let assassin = bf(&s, P0, &ROYAL_ASSASSIN);
    assert_eq!(pt(&s, assassin), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &RAMSES_ASSASSIN_LORD)), (4, 4));
    let s = attack(&s, P0, &[assassin], P1);
    let s = advance_until(&s, |s| s.is_finished());
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

fn dream() -> CounterKind {
    CounterKind::Named("dream".into())
}

/// Rasputin: a dream counter and a Goblin for the opponent; then mana, at
/// least one counter's worth, or a Knight.
#[test]
fn rasputin_dreams() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RASPUTIN_THE_ONEIROMANCER])
        .build();
    let s = resolve_top(&play(&s, P0, &RASPUTIN_THE_ONEIROMANCER, vec![]));
    let rasputin = bf(&s, P0, &RASPUTIN_THE_ONEIROMANCER);
    assert_eq!(s.object(rasputin).unwrap().counter(&dream()), 1);
    assert_eq!(called(&s, P1, "Goblin").len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[RASPUTIN_THE_ONEIROMANCER])
        .counters(P0, &RASPUTIN_THE_ONEIROMANCER, dream(), 3)
        .build();
    let rasputin = bf(&s, P0, &RASPUTIN_THE_ONEIROMANCER);
    let mana = |x| activate_x(&s, P0, rasputin, 1, vec![], Payment::default(), x);
    assert!(mana(0).is_err() && mana(4).is_err());
    let two = mana(2).unwrap();
    assert_eq!(two.player(P0).mana_pool.get(ManaType::Colorless), 2);
    assert_eq!(two.object(rasputin).unwrap().counter(&dream()), 1);
    let s = use_ability(&s, P0, &RASPUTIN_THE_ONEIROMANCER, "Knight", vec![]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(rasputin).unwrap().counter(&dream()), 2);
    let knight = called(&s, P0, "Knight")[0];
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(knight)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Rohgahh: Dragons for Kobold spells ({2}), Kobolds for Dragon spells.
#[test]
fn rohgahh_trades_kobolds_and_dragons() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ROHGAHH_KHER_KEEP_OVERLORD])
        .hand(P0, &[CRIMSON_KOBOLDS, SHIVAN_DRAGON])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRIMSON_KOBOLDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&pay(&s, P0, Some(Payment::from_pool())));
    assert_eq!(pt(&s, called(&s, P0, "Dragon")[0]), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &CRIMSON_KOBOLDS)), (2, 3));
    let s = resolve_top(&cast(&s, P0, &SHIVAN_DRAGON, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, called(&s, P0, "Kobolds of Kher Keep")[0]), (2, 3));
}

/// Shanid: a card and 1 life for each legendary land played or spell cast.
#[test]
fn shanid_studies_legends() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SHANID_SLEEPERS_SCOURGE])
        .hand(P0, &[KARAKAS, ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_stack(&play_land(&s, P0, &KARAKAS));
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (19, 3));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &ISAMARU_HOUND_OF_KONDA,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (18, 3));
    assert!(s.has_keyword(bf(&s, P0, &ISAMARU_HOUND_OF_KONDA), Keyword::Menace));
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 18);
}

/// Sivitri +1: 2 life for each creature that attacks you or your
/// planeswalkers, until your next turn, later arrivals too.
#[test]
fn sivitri_taxes_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[SIVITRI_DRAGON_MASTER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &SIVITRI_DRAGON_MASTER, "+1", vec![]).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let creatures = s.creatures_controlled_by(P1);
    let mut attacked = attack(&s, P1, &creatures, P0);
    if attacked
        .pending
        .as_ref()
        .is_some_and(|d| matches!(d, Decision::EffectChoice { .. }))
    {
        attacked = pay(&attacked, P1, Some(Payment::default()));
    }
    assert_eq!(attacked.player(P1).life, 16);
    let sivitri = bf(&s, P0, &SIVITRI_DRAGON_MASTER);
    let at_her = AttackDeclaration {
        attacker: creatures[0],
        target: AttackTarget::Planeswalker(sivitri),
    };
    let mut attacked = act(&s, GameAction::declare_attackers(P1, vec![at_her]).build());
    if attacked
        .pending
        .as_ref()
        .is_some_and(|d| matches!(d, Decision::EffectChoice { .. }))
    {
        attacked = pay(&attacked, P1, Some(Payment::default()));
    }
    assert_eq!(attacked.player(P1).life, 18);
}

/// Sivitri −3 and −7.
#[test]
fn sivitri_serves_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[SIVITRI_DRAGON_MASTER, SHIVAN_DRAGON])
        .counters(P0, &SIVITRI_DRAGON_MASTER, CounterKind::Loyalty, 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, SHIVAN_DRAGON, HILL_GIANT])
        .build();
    let searched = resolve_top(&use_ability(&s, P0, &SIVITRI_DRAGON_MASTER, "−3", vec![]).unwrap());
    let dragon = find_in_library(&searched, P0, &SHIVAN_DRAGON);
    let searched = match dragon {
        Some(d) => choose(&searched, P0, vec![d]),
        None => searched,
    };
    assert!(searched.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
    let s = resolve_top(&use_ability(&s, P0, &SIVITRI_DRAGON_MASTER, "−7", vec![]).unwrap());
    bf(&s, P0, &SHIVAN_DRAGON);
    assert!(s.permanents_controlled_by(P1).is_empty());
}

fn tetsuo_attacks(equipped: bool) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TETSUO_IMPERIAL_CHAMPION])
        .hand(P0, &[LIGHTNING_HELIX, FISSURE])
        .hand(P1, &[MURDER, NATURALIZE])
        .step(Step::DeclareAttackers);
    let s = plenty(s, P1);
    let s = if equipped {
        s.attached(P0, &BONESPLITTER, P0, &TETSUO_IMPERIAL_CHAMPION)
            .attached(P0, &LOXODON_WARHAMMER, P0, &TETSUO_IMPERIAL_CHAMPION)
            .build()
    } else {
        s.battlefield(P0, &[LOXODON_WARHAMMER]).build()
    };
    let tetsuo = bf(&s, P0, &TETSUO_IMPERIAL_CHAMPION);
    attack(&s, P0, &[tetsuo], P1)
}

/// Tetsuo: damage equal to the greatest mana value among his Equipment, as
/// he last existed if he's gone.
#[test]
fn tetsuo_strikes_with_his_equipment() {
    let bare = tetsuo_attacks(false);
    assert!(bare.stack.is_empty() && bare.pending.is_none());
    let s = option(&tetsuo_attacks(true), P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(resolve_top(&s).player(P1).life, 17);
    // Killed in response.
    let tetsuo = Target::Object(bf(&s, P0, &TETSUO_IMPERIAL_CHAMPION));
    let dead = play(&act(&s, GameAction::pass(P0)), P1, &MURDER, vec![tetsuo]);
    assert_eq!(resolve_top(&dead).player(P1).life, 17);
}

/// Tetsuo's other mode: an instant or sorcery with mana value up to that.
#[test]
fn tetsuo_casts_a_spell() {
    let s = resolve_top(&option(&tetsuo_attacks(true), P0, 1));
    let me = |t| vec![Target::Player(t)];
    let tetsuo = Target::Object(bf(&s, P0, &TETSUO_IMPERIAL_CHAMPION));
    assert!(
        try_cast(&s, P0, &FISSURE, vec![tetsuo], free()).is_err(),
        "mana value 5"
    );
    let cast = try_cast(&s, P0, &LIGHTNING_HELIX, me(P1), free()).unwrap();
    assert_eq!(resolve_top(&cast).player(P1).life, 17);
    let declined = option(&s, P0, 0);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
}

/// The Ever-Changing 'Dane becomes the creature sacrificed, as it last
/// existed, and keeps the ability to do it again.
#[test]
fn dane_keeps_changing() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_EVER_CHANGING_DANE, SERRA_ANGEL, HILL_GIANT])
        .counters(P0, &THE_EVER_CHANGING_DANE, CounterKind::PlusOnePlusOne, 1)
        .build();
    let dane = bf(&s, P0, &THE_EVER_CHANGING_DANE);
    let eat = |s: &GameState, food: ObjectId| {
        let i = ability_index(s, dane, "becomes a copy");
        activate(s, P0, dane, i, vec![], sacrificing(food)).map(|s| resolve_top(&s))
    };
    assert!(eat(&s, dane).is_err());
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = eat(&s, angel).unwrap();
    assert_eq!(face_name(&s, dane), "Serra Angel");
    assert_eq!(pt(&s, dane), (5, 5));
    assert!(s.has_keyword(dane, Keyword::Flying));
    let s = eat(&s, giant).unwrap();
    assert_eq!(
        (face_name(&s, dane).as_str(), pt(&s, dane)),
        ("Hill Giant", (4, 4))
    );
    ability_index(&s, dane, "becomes a copy");
}

/// The Lady of Otaria: three Dwarves for her mana cost; at each end step
/// after a land of yours went from the battlefield to a graveyard, the
/// Dwarves among the top four.
#[test]
fn lady_of_otaria_gathers_dwarves() {
    let s = Scenario::new()
        .hand(P0, &[THE_LADY_OF_OTARIA])
        .battlefield(
            P0,
            &[
                DWARVEN_WARRIORS,
                DWARVEN_WARRIORS,
                DWARVEN_WARRIORS,
                HILL_GIANT,
            ],
        )
        .build();
    let dwarves = s.find_all_on_battlefield(P0, &DWARVEN_WARRIORS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let tapped = |ids: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Printed),
        ..tapping(ids)
    };
    assert!(
        try_cast(
            &s,
            P0,
            &THE_LADY_OF_OTARIA,
            vec![],
            tapped(&[dwarves[0], dwarves[1], giant])
        )
        .is_err()
    );
    let s = resolve_top(&cast(&s, P0, &THE_LADY_OF_OTARIA, vec![], tapped(&dwarves)));
    bf(&s, P0, &THE_LADY_OF_OTARIA);

    let end = |mine: bool| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[THE_LADY_OF_OTARIA, FOREST])
            .battlefield(P1, &[ISLAND])
            .hand(P0, &[DEMOLISH])
            .library(
                P0,
                &[
                    DWARVEN_WARRIORS,
                    HILL_GIANT,
                    DWARVEN_WARRIORS,
                    FOREST,
                    SHOCK,
                ],
            )
            .build();
        let land = if mine {
            bf(&s, P0, &FOREST)
        } else {
            bf(&s, P1, &ISLAND)
        };
        let s = play(&s, P0, &DEMOLISH, vec![Target::Object(land)]);
        through_end_step(&s)
    };
    assert!(end(false).pending.is_none());
    let s = end(true);
    let top = s.player(P0).library.clone();
    assert!(refused(&s, P0, vec![top[1]]));
    let s = choose(&s, P0, vec![top[0], top[2]]);
    assert_eq!(
        (s.player(P0).hand.len(), s.player(P0).library.len()),
        (2, 3)
    );
}

/// Tobias: a Zombie for each nontoken creature you controlled that died this
/// turn, himself included.
#[test]
fn tobias_avenges_the_fallen() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TOBIAS_DOOMED_CONQUEROR, GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DAMNATION])
        .build();
    let s = resolve_stack(&play(&s, P0, &DAMNATION, vec![]));
    assert_eq!(called(&s, P0, "Zombie").len(), 3);
}

/// Tor Wauki: your other sources' noncombat damage is 1 more; his own
/// trigger's isn't, and gains life.
#[test]
fn tor_wauki_adds_one() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TOR_WAUKI_THE_YOUNGER, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 15));
    let s = hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.player(P1).life, 13);
}

/// Torsten: any number of the creature and land cards among the top seven;
/// seven Soldiers when he dies.
#[test]
fn torsten_founds_benalia() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TORSTEN_FOUNDER_OF_BENALIA])
        .library(
            P0,
            &[
                FOREST,
                HILL_GIANT,
                SHOCK,
                SOL_RING,
                ORNITHOPTER,
                ISLAND,
                SHOCK,
                KARAKAS,
            ],
        )
        .build();
    let s = resolve_top(&play(&s, P0, &TORSTEN_FOUNDER_OF_BENALIA, vec![]));
    let top = s.player(P0).library.clone();
    assert!(refused(&s, P0, vec![top[2]]) && refused(&s, P0, vec![top[7]]));
    let s = choose(&s, P0, vec![top[0], top[1], top[4]]);
    assert_eq!(
        (s.player(P0).hand.len(), s.player(P0).library.len()),
        (3, 5)
    );
    let s = plenty(Scenario::new(), P0).hand(P0, &[MURDER]).add_to(&s);
    let torsten = bf(&s, P0, &TORSTEN_FOUNDER_OF_BENALIA);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![Target::Object(torsten)]));
    assert_eq!(called(&s, P0, "Soldier").len(), 7);
}

#[test]
fn two_headed_hellkite_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[TWO_HEADED_HELLKITE])
        .unknown_library(P0, 3)
        .step(Step::DeclareAttackers)
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &TWO_HEADED_HELLKITE)], P1));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Unite the Coalition: five modes, repeats allowed, in the printed order.
#[test]
fn unite_the_coalition_does_five_things() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[UNITE_THE_COALITION])
        .battlefield(P1, &[SERRA_ANGEL, SOL_RING])
        .graveyard(P1, &[SHOCK, FOREST])
        .unknown_library(P0, 2)
        .build();
    let card = s.find_in_hand(P0, &UNITE_THE_COALITION).unwrap();
    let (angel, ring) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &SOL_RING));
    let with = |modes: Vec<usize>, targets: Vec<Target>| {
        let action = GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    let (me, you) = (Target::Player(P0), Target::Player(P1));
    let (angel, ring) = (Target::Object(angel), Target::Object(ring));
    let all = resolve_top(&with(vec![0, 1, 2, 3, 4], vec![angel, me, you, you, ring]).unwrap());
    assert!(all.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(all.player(P0).hand.len(), 1);
    assert_eq!(exiled_owned_by(&all, P1).len(), 2);
    assert_eq!(all.player(P1).life, 18);
    // Destroyed after the graveyard was exiled.
    assert!(all.find_in_graveyard(P1, &SOL_RING).is_some());
    let shots = resolve_top(&with(vec![3; 5], vec![you; 5]).unwrap());
    assert_eq!(shots.player(P1).life, 10);
    assert!(with(vec![3; 4], vec![you; 4]).is_err());
}

fn egg() -> CounterKind {
    CounterKind::Named("egg".into())
}

/// Xira: an egg counter on another creature without one; when it dies with
/// it, a card and an Insect, even with Xira gone.
#[test]
fn xira_lays_eggs() {
    let s = Scenario::new()
        .battlefield(P0, &[XIRA_THE_GOLDEN_STING])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, egg(), 1)
        .hand(P0, &[MURDER, MURDER])
        .unknown_library(P0, 3)
        .step(Step::DeclareAttackers)
        .build();
    let xira = bf(&s, P0, &XIRA_THE_GOLDEN_STING);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[xira], P1);
    let bears = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))],
    };
    assert!(apply(&s, bears, &ApplyFlags::NONE).is_err());
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.object(giant).unwrap().counter(&egg()), 1);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s = play(&s, P0, &MURDER, vec![Target::Object(xira)]);
    let mut bare = s.clone();
    bare.object_mut(giant).unwrap().counters.clear();
    let dies = |s: &GameState| resolve_stack(&play(s, P0, &MURDER, vec![Target::Object(giant)]));
    let s = dies(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    let insect = called(&s, P0, "Insect")[0];
    assert!(s.has_keyword(insect, Keyword::Flying));
    let bare = dies(&bare);
    assert!(bare.player(P0).hand.is_empty() && called(&bare, P0, "Insect").is_empty());
}

/// Verrak, Warped Sengir: the life paid for an ability, paid again, copies
/// it; an ability with no life in its cost isn't noticed.
#[test]
fn verrak_pays_twice() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VERRAK_WARPED_SENGIR, GREED, MIND_STONE])
        .unknown_library(P0, 5)
        .build();
    let s2 = use_ability(&s, P0, &GREED, "Draw", vec![]).unwrap();
    assert_eq!((s2.player(P0).life, s2.stack.len()), (18, 2));
    let s2 = resolve_stack(&pay(&resolve_top(&s2), P0, Some(Payment::default())));
    assert_eq!((s2.player(P0).life, s2.player(P0).hand.len()), (16, 2));
    let stone = use_ability(&s, P0, &MIND_STONE, "Draw", vec![]).unwrap();
    assert_eq!(stone.stack.len(), 1);
}

/// Stangg, Echo Warrior: the Twin enters attacking with copies of what's
/// attached to Stangg; they're all sacrificed at the end step.
#[test]
fn stangg_brings_his_twin() {
    let s = Scenario::new()
        .battlefield(P0, &[STANGG_ECHO_WARRIOR])
        .attached(P0, &BONESPLITTER, P0, &STANGG_ECHO_WARRIOR)
        .attached(P0, &RANCOR, P0, &STANGG_ECHO_WARRIOR)
        .battlefield(P0, &[SHORT_SWORD])
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let stangg = bf(&s, P0, &STANGG_ECHO_WARRIOR);
    let s = resolve_top(&attack(&s, P0, &[stangg], P1));
    let twin = called(&s, P0, "Stangg Twin")[0];
    // 3/4 with Bonesplitter's and Rancor's +2/+0 each.
    assert_eq!(pt(&s, twin), (7, 4));
    assert!(s.object(twin).unwrap().tapped);
    let counts =
        |s: &GameState| ["Bonesplitter", "Rancor", "Short Sword"].map(|n| called(s, P0, n).len());
    assert_eq!(counts(&s), [2, 2, 1]);
    let hit = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(hit.player(P1).life, 20 - 7 - 7);
    let next = advance_until(&hit, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(called(&next, P0, "Stangg Twin").is_empty());
    assert_eq!(counts(&next), [1, 1, 1]);
}

/// Jared Carthalion: a five-color Kavu; counters by each target's own
/// colors; two Treasures and a card only for a card of all colors.
#[test]
fn jared_carthalion_counts_colors() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[JARED_CARTHALION, WATCHWOLF, FUSION_ELEMENTAL, ORNITHOPTER],
        )
        .counters(P0, &JARED_CARTHALION, CounterKind::Loyalty, 1)
        .graveyard(P0, &[WATCHWOLF, FUSION_ELEMENTAL, SHOCK])
        .unknown_library(P0, 3)
        .build();
    let used = |label: &str, t| use_ability(&s, P0, &JARED_CARTHALION, label, t);
    let kavu = resolve_top(&used("+1", vec![]).unwrap());
    let token = called(&kavu, P0, "Kavu")[0];
    assert_eq!(pt(&kavu, token), (3, 3));
    assert!(kavu.has_keyword(token, Keyword::Trample));
    assert_eq!(kavu.characteristics(token).unwrap().colors.len(), 5);
    let on = |card: &OracleId| Target::Object(bf(&s, P0, card));
    let counters = |s: &GameState, card: &OracleId| {
        s.object(bf(s, P0, card))
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    let two = resolve_top(&used("−3", vec![on(&WATCHWOLF), on(&FUSION_ELEMENTAL)]).unwrap());
    assert_eq!(
        (
            counters(&two, &WATCHWOLF),
            counters(&two, &FUSION_ELEMENTAL)
        ),
        (2, 5)
    );
    let colorless = resolve_top(&used("−3", vec![on(&ORNITHOPTER)]).unwrap());
    assert_eq!(counters(&colorless, &ORNITHOPTER), 0);
    assert!(used("−3", vec![]).is_ok());
    let dead = |card: &OracleId| vec![Target::Object(s.find_in_graveyard(P0, card).unwrap())];
    assert!(used("−6", dead(&SHOCK)).is_err());
    let after = |card: &OracleId| {
        let s = resolve_top(&used("−6", dead(card)).unwrap());
        assert!(s.find_in_hand(P0, card).is_some());
        (s.player(P0).hand.len(), called(&s, P0, "Treasure").len())
    };
    assert_eq!(after(&WATCHWOLF), (1, 0));
    assert_eq!(after(&FUSION_ELEMENTAL), (2, 2));
}
