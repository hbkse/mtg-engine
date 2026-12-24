//! Behaviour tests for the green Commander 2014 (C14) cards, checked
//! against their Oracle texts and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// `player`'s permanents named `name`.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().name.starts_with(name))
        .collect()
}

/// Thunderfoot Baloth: with no commander, a 5/5 with trample that gives the
/// others nothing.
#[test]
fn thunderfoot_baloth_without_a_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERFOOT_BALOTH, GRIZZLY_BEARS])
        .build();
    let (baloth, bears) = (bf(&s, P0, &THUNDERFOOT_BALOTH), bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!((pt(&s, baloth), pt(&s, bears)), ((5, 5), (2, 2)));
    assert!(s.has_keyword(baloth, Keyword::Trample));
    assert!(!s.has_keyword(bears, Keyword::Trample));
}

/// P0 attacks with these creatures, each blocked by a Wall of Stone, and
/// assigns `unblocked`'s damage as though they weren't blocked.
fn behemoth_combat(attackers: &[OracleId], unblocked: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SIEGE_BEHEMOTH, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[WALL_OF_STONE, WALL_OF_STONE, WALL_OF_STONE])
        .build();
    let who: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
    let walls = s.find_all_on_battlefield(P1, &WALL_OF_STONE);
    let s = to_declare_blockers(&attack(&s, P0, &who, P1));
    let blocks = who
        .iter()
        .zip(walls)
        .map(|(attacker, blocker)| BlockDeclaration {
            blocker,
            attacker: *attacker,
        })
        .collect();
    let mut s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    for _ in 0..20 {
        if s.turn.step == Step::EndOfCombat {
            return s;
        }
        s = match s.pending.clone() {
            Some(
                ref d @ Decision::AssignCombatDamage {
                    attacker,
                    amount,
                    as_though_unblocked,
                    ..
                },
            ) => {
                let card = s.object(attacker).unwrap().card.oracle_id.clone().unwrap();
                let assignment = if unblocked.contains(&card) {
                    let target = as_though_unblocked.expect("it may");
                    vec![DamageAssignment { target, amount }]
                } else {
                    default_damage_assignment(d)
                };
                let player = P0;
                act(&s, GameAction::AssignCombatDamage { player, assignment })
            }
            _ => act(&s, GameAction::pass(s.priority.unwrap())),
        };
    }
    panic!("combat didn't end");
}

/// Siege Behemoth: while it attacks, each of your creatures may assign its
/// damage as though it weren't blocked, chosen for each (the ruling).
#[test]
fn siege_behemoth_lets_each_creature_past_its_blocker() {
    let all = [SIEGE_BEHEMOTH, GRIZZLY_BEARS, HILL_GIANT];
    assert_eq!(behemoth_combat(&all, &all).player(P1).life, 8);
    assert_eq!(behemoth_combat(&all, &[]).player(P1).life, 20);
    let some = behemoth_combat(&all, &[GRIZZLY_BEARS]);
    assert_eq!(some.player(P1).life, 18);
    let damage: Vec<i32> = some
        .find_all_on_battlefield(P1, &WALL_OF_STONE)
        .iter()
        .map(|w| some.object(*w).unwrap().damage)
        .collect();
    assert_eq!(damage, vec![7, 0, 3]);
}

/// Siege Behemoth: not attacking, it lets nothing through.
#[test]
fn siege_behemoth_at_home_does_nothing() {
    let s = behemoth_combat(&[GRIZZLY_BEARS], &[]);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.has_keyword(bf(&s, P0, &SIEGE_BEHEMOTH), Keyword::Hexproof));
}

fn sifter_enters() -> GameState {
    let s = plenty(
        plenty(
            Scenario::new()
                .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, FLAMEKIN_BRAWLER])
                .graveyard(P1, &[HILL_GIANT, GRIZZLY_BEARS])
                .hand(P0, &[GRAVE_SIFTER])
                .hand(P1, &[MURDER]),
            P0,
        ),
        P1,
    )
    .build();
    play(&s, P0, &GRAVE_SIFTER, vec![])
}

/// Grave Sifter: each player's type counts for that player alone (the
/// ruling), and any number of the cards may come back.
#[test]
fn grave_sifter_returns_each_players_own_type() {
    let s = name(&resolve_top(&sifter_enters()), P0, "Bear");
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giants = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![giants],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = name(&choose(&s, P0, vec![bears]), P1, "Giant");
    let theirs = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let both = choose(&s, P1, vec![theirs]);
    assert!(both.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(both.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(both.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(both.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let none = choose(&s, P1, vec![]);
    assert!(none.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(none.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Grave Sifter killed in response: its trigger still works, and it's an
/// Elemental card in the graveyard itself.
#[test]
fn grave_sifter_can_return_itself() {
    let s = sifter_enters();
    let sifter = bf(&s, P0, &GRAVE_SIFTER);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &MURDER, vec![Target::Object(sifter)]);
    let s = name(&resolve_top(&s), P0, "Elemental");
    let sifter = s.find_in_graveyard(P0, &GRAVE_SIFTER).unwrap();
    let brawler = s.find_in_graveyard(P0, &FLAMEKIN_BRAWLER).unwrap();
    let s = name(&choose(&s, P0, vec![sifter, brawler]), P1, "Elf");
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GRAVE_SIFTER).is_some());
    assert!(s.find_in_hand(P0, &FLAMEKIN_BRAWLER).is_some());
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Lifeblood Hydra enters with X counters, and gives life and cards for its
/// power as it died (the ruling).
#[test]
fn lifeblood_hydra_pays_out_its_power() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[LIFEBLOOD_HYDRA, TITANS_STRENGTH, MURDER])
            .library(P0, &[FOREST])
            .unknown_library(P0, 9),
        P0,
    )
    .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &LIFEBLOOD_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let hydra = bf(&s, P0, &LIFEBLOOD_HYDRA);
    assert_eq!(pt(&s, hydra), (3, 3));
    assert!(s.has_keyword(hydra, Keyword::Trample));
    let s = play(&s, P0, &TITANS_STRENGTH, vec![Target::Object(hydra)]);
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    let s = resolve_top(&play(&s, P0, &MURDER, vec![Target::Object(hydra)]));
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (26, 6));
}

/// Creeperhulk: base 5/5 and trample until end of turn, counters and other
/// bonuses applying on top (the ruling).
#[test]
fn creeperhulk_makes_a_creature_as_big_as_itself() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[CREEPERHULK, GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[GIANT_GROWTH])
            .unknown_library(P1, 2),
        P0,
    )
    .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &GIANT_GROWTH, vec![Target::Object(bears)]);
    let grow = |id| {
        let at = vec![Target::Object(id)];
        use_ability(&s, P0, &CREEPERHULK, "base power and toughness", at)
    };
    assert!(grow(giant).is_err(), "a creature you control");
    let s = resolve_top(&grow(bears).unwrap());
    assert_eq!(pt(&s, bears), (9, 9));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(!s.has_keyword(bears, Keyword::Trample));
}

/// Wolfcaller's Howl: a Wolf for the opponent with four or more cards in
/// hand as it resolves (the ruling).
#[test]
fn wolfcallers_howl_needs_four_cards_in_their_hand() {
    let wolves = |cards| {
        let s = at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[WOLFCALLERS_HOWL])
                .unknown_hand(P0, 5)
                .unknown_hand(P1, cards),
            P0,
        );
        named(&resolve_top(&s), P0, "Wolf").len()
    };
    // The Howl itself is named "Wolfcaller's Howl".
    assert_eq!((wolves(3), wolves(4), wolves(5)), (1, 2, 2));
}

/// Song of the Dryads: the permanent is a colorless Forest land and nothing
/// else, with {T}: Add {G} and none of its own abilities; it keeps its name
/// and supertypes (the ruling).
#[test]
fn song_of_the_dryads_turns_a_permanent_into_a_forest() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL, FREYALISE_LLANOWARS_FURY, GRIZZLY_BEARS])
            .attached(P1, &BONESPLITTER, P1, &GRIZZLY_BEARS)
            .hand(P0, &[SONG_OF_THE_DRYADS]),
        P0,
    )
    .build();
    let sing = |id| play(&s, P0, &SONG_OF_THE_DRYADS, vec![Target::Object(id)]);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let sung = sing(angel);
    let now = sung.characteristics(angel).unwrap();
    assert_eq!(now.name, "Serra Angel");
    assert_eq!(now.types, vec![CardType::Land]);
    assert!(now.has_subtype("Forest") && !now.has_subtype("Angel"));
    assert!(now.colors.is_empty());
    assert!(!sung.has_keyword(angel, Keyword::Flying));
    let tap = act(&sung, GameAction::pass(P0));
    let tap = activate(&tap, P1, angel, 0, vec![], Payment::default()).unwrap();
    assert!(tap.object(angel).unwrap().tapped);
    assert_eq!(tap.player(P1).mana_pool.get(ManaType::Green), 1);

    let walker = bf(&s, P1, &FREYALISE_LLANOWARS_FURY);
    let sung = sing(walker);
    let now = sung.characteristics(walker).unwrap();
    assert!(now.supertypes.contains(&Supertype::Legendary));
    assert_eq!(sung.abilities_of(walker).len(), 1, "only {{T}}: Add {{G}}");

    let splitter = bf(&s, P1, &BONESPLITTER);
    let sung = sing(splitter);
    assert!(sung.object(splitter).unwrap().attached_to.is_none());
    assert_eq!(pt(&sung, bf(&sung, P1, &GRIZZLY_BEARS)), (2, 2));
}

/// Titania returns a land card as she enters, and each land you lose from
/// the battlefield leaves a 5/3.
#[test]
fn titania_protector_of_argoth_trades_lands_for_elementals() {
    let s = plenty(
        Scenario::new()
            .graveyard(P0, &[WASTELAND])
            .battlefield(P0, &[FOREST])
            .battlefield(P1, &[STRIP_MINE])
            .hand(P0, &[TITANIA_PROTECTOR_OF_ARGOTH]),
        P0,
    )
    .build();
    let waste = s.find_in_graveyard(P0, &WASTELAND).unwrap();
    let s = play(&s, P0, &TITANIA_PROTECTOR_OF_ARGOTH, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(waste)]));
    assert!(s.find_on_battlefield(P0, &WASTELAND).is_some());
    let theirs = bf(&s, P1, &STRIP_MINE);
    let i = ability_index(&s, bf(&s, P0, &WASTELAND), "Destroy target nonbasic land");
    let waste = bf(&s, P0, &WASTELAND);
    let s = activate(
        &s,
        P0,
        waste,
        i,
        vec![Target::Object(theirs)],
        Payment::default(),
    );
    let s = resolve_stack(&s.unwrap());
    assert!(s.find_in_graveyard(P1, &STRIP_MINE).is_some());
    let made = named(&s, P0, "Elemental");
    assert_eq!(made.len(), 1, "yours, not theirs");
    assert_eq!(pt(&s, made[0]), (5, 3));
}

/// Freyalise: an Elf Druid that taps for {G}; an artifact or enchantment
/// destroyed; a card for each green creature you control.
#[test]
fn freyalise_llanowars_fury() {
    let s = Scenario::new()
        .battlefield(P0, &[FREYALISE_LLANOWARS_FURY, GRIZZLY_BEARS])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &FREYALISE_LLANOWARS_FURY, CounterKind::Loyalty, 3)
        .battlefield(P1, &[SOL_RING, LLANOWAR_ELVES])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let fury = |t, targets| use_ability(&s, P0, &FREYALISE_LLANOWARS_FURY, t, targets);
    let up = resolve_top(&fury("+2", vec![]).unwrap());
    let elf = named(&up, P0, "Elf Druid")[0];
    assert_eq!(pt(&up, elf), (1, 1));
    let up = advance_until(&up, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let up = activate(&up, P0, elf, 0, vec![], Payment::default()).unwrap();
    assert_eq!(up.player(P0).mana_pool.get(ManaType::Green), 1);
    let elves = Target::Object(bf(&s, P1, &LLANOWAR_ELVES));
    assert!(fury("−2", vec![elves]).is_err());
    let ring = Target::Object(bf(&s, P1, &SOL_RING));
    let down = resolve_top(&fury("−2", vec![ring]).unwrap());
    assert!(down.find_in_graveyard(P1, &SOL_RING).is_some());
    let drew = resolve_top(&fury("−6", vec![]).unwrap());
    assert_eq!(drew.player(P0).hand.len(), 2);
}

/// Sylvan Offering: an X/X Treefolk and X Elf Warriors for each of the two.
#[test]
fn sylvan_offering_gives_both_players_elves_and_a_treefolk() {
    let s = plenty(Scenario::new().hand(P0, &[SYLVAN_OFFERING]), P0).build();
    let s = cast_x(&s, P0, &SYLVAN_OFFERING, vec![], 2, Payment::from_pool());
    let s = resolve_top(&s);
    for p in [P0, P1] {
        assert_eq!(pt(&s, named(&s, p, "Treefolk")[0]), (2, 2));
        assert_eq!(named(&s, p, "Elf Warrior").len(), 2);
        assert_eq!(s.permanents_controlled_by(p).len(), 3);
    }
}

/// Wave of Vitriol: artifacts, enchantments and nonbasic lands go; a player
/// may find a basic land for each land they lost, tapped.
#[test]
fn wave_of_vitriol_replaces_nonbasic_lands() {
    let s = plenty(
        Scenario::new()
            .battlefield(
                P0,
                &[SOL_RING, STRIP_MINE, WASTELAND, FOREST, GRIZZLY_BEARS],
            )
            .battlefield(P1, &[WASTELAND, ORNITHOPTER, HILL_GIANT])
            .library(P0, &[ISLAND, SWAMP, PLAINS, WASTELAND])
            .library(P1, &[MOUNTAIN, FOREST])
            .hand(P0, &[WAVE_OF_VITRIOL]),
        P0,
    )
    .build();
    let s = play(&s, P0, &WAVE_OF_VITRIOL, vec![]);
    let left: Vec<_> = s.permanents().map(|o| o.card.name.to_string()).collect();
    assert_eq!(left, ["Forest", "Grizzly Bears", "Hill Giant"]);
    let s = option(&s, P0, 1);
    let find = |cards: &[&OracleId]| {
        let objects = cards
            .iter()
            .map(|c| find_in_library(&s, P0, c).unwrap())
            .collect();
        let found = GameAction::ChooseObjects {
            player: P0,
            objects,
        };
        apply(&s, found, &ApplyFlags::NONE)
    };
    assert!(find(&[&ISLAND, &SWAMP, &PLAINS]).is_err(), "two lands lost");
    assert!(find(&[&WASTELAND]).is_err());
    let s = find(&[&ISLAND, &SWAMP]).unwrap();
    for land in [&ISLAND, &SWAMP] {
        assert!(s.object(bf(&s, P0, land)).unwrap().tapped);
    }
    let not = option(&s, P1, 0);
    assert_eq!(not.permanents_controlled_by(P1).len(), 1);
    let s = option(&s, P1, 1);
    let mountain = find_in_library(&s, P1, &MOUNTAIN).unwrap();
    let s = choose(&s, P1, vec![mountain]);
    assert!(s.object(bf(&s, P1, &MOUNTAIN)).unwrap().tapped);
}

/// Wave of Vitriol: a player who lost no land isn't asked to search.
#[test]
fn wave_of_vitriol_offers_nothing_for_no_lands() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[SOL_RING, FOREST])
            .library(P0, &[ISLAND])
            .hand(P0, &[WAVE_OF_VITRIOL]),
        P0,
    )
    .build();
    let s = play(&s, P0, &WAVE_OF_VITRIOL, vec![]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
}
