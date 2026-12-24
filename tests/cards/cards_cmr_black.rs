//! Behaviour tests for Commander Legends' (CMR) black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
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

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// A position with Murder in P0's hand and more mana than it needs.
fn with_murder(mine: &[OracleId]) -> Scenario {
    plenty(
        Scenario::new().battlefield(P0, mine).hand(P0, &[MURDER]),
        P0,
    )
}

/// Murders P0's `victim`, leaving its triggers on the stack.
fn murder(s: &GameState, victim: &OracleId) -> GameState {
    play(s, P0, &MURDER, vec![obj(bf(s, P0, victim))])
}

#[test]
fn demonic_lore_draws_three_then_costs_two_life_a_card() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[DEMONIC_LORE, FOREST])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let s = settle(&play(&s, P0, &DEMONIC_LORE, vec![]));
    assert_eq!(s.player(P0).hand.len(), 4);
    let s = through_end_step(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (12, 20));
}

#[test]
fn elvish_doomsayer_makes_the_opponent_discard() {
    let s = with_murder(&[ELVISH_DOOMSAYER])
        .hand(P1, &[FOREST, SWAMP])
        .build();
    let s = resolve_top(&murder(&s, &ELVISH_DOOMSAYER));
    let swamp = s.find_in_hand(P1, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![swamp]);
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

#[test]
fn elvish_dreadlord_shrinks_only_non_elves() {
    let s = with_murder(&[ELVISH_DREADLORD, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let s = resolve_top(&murder(&s, &ELVISH_DREADLORD));
    assert_eq!(pt(&s, bf(&s, P0, &LLANOWAR_ELVES)), (1, 1));
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (1, 1));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn eyeblight_cullers_makes_elves_and_mills() {
    let s = with_murder(&[EYEBLIGHT_CULLERS])
        .library(P0, &[FOREST, FOREST, FOREST, SWAMP])
        .build();
    let s = resolve_top(&murder(&s, &EYEBLIGHT_CULLERS));
    let elves = named(&s, P0, "Elf Warrior Token");
    assert_eq!(elves.len(), 3);
    assert_eq!(pt(&s, elves[0]), (1, 1));
    assert_eq!(s.player(P0).library.len(), 1);
    // Murder, Cullers and the three milled.
    assert_eq!(s.player(P0).graveyard.len(), 5);
}

#[test]
fn keskit_sacrifices_three_others_and_keeps_two_of_three() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                KESKIT_THE_FLESH_SCULPTOR,
                ORNITHOPTER,
                SOL_RING,
                GRIZZLY_BEARS,
                FOREST,
            ],
        )
        .library(P0, &[SHOCK, MURDER, SWAMP, FOREST])
        .build();
    let id = |card: &OracleId| bf(&s, P0, card);
    let keskit = id(&KESKIT_THE_FLESH_SCULPTOR);
    let (thopter, ring, bears) = (id(&ORNITHOPTER), id(&SOL_RING), id(&GRIZZLY_BEARS));
    let i = ability_index(&s, keskit, "Sacrifice three other");
    let go = |paid: &[ObjectId]| {
        let payment = Payment {
            additional: paid.iter().map(|p| AdditionalCost::Sacrifice(*p)).collect(),
            ..Payment::from_pool()
        };
        activate(&s, P0, keskit, i, vec![], payment)
    };
    assert!(go(&[thopter, ring]).is_err(), "three of them");
    assert!(go(&[thopter, ring, keskit]).is_err(), "others");
    assert!(go(&[thopter, ring, id(&FOREST)]).is_err(), "not a land");
    let s = resolve_top(&go(&[thopter, ring, bears]).unwrap());
    let library = s.player(P0).library.clone();
    let s = choose(&s, P0, vec![library[0], library[2]]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &MURDER).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// It triggers for each Elf of yours that dies, Miara included, each one
/// paid for or not.
#[test]
fn miara_draws_for_each_elf_paid_for() {
    let s = plenty(
        Scenario::new()
            .battlefield(
                P0,
                &[MIARA_THORN_OF_THE_GLADE, LLANOWAR_ELVES, GRIZZLY_BEARS],
            )
            .battlefield(P1, &[LLANOWAR_ELVES])
            .hand(P0, &[DAMNATION])
            .unknown_library(P0, 3),
        P0,
    )
    .build();
    let s = play(&s, P0, &DAMNATION, vec![]);
    assert_eq!(s.stack.len(), 2);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (19, 1));
    let s = pay(&resolve_top(&s), P0, None);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (19, 1));
    assert!(s.stack.is_empty());
}

#[test]
fn nadier_grows_with_leaving_tokens_and_leaves_that_many_elves() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[NADIER_AGENT_OF_THE_DUSKENEL, GRIZZLY_BEARS])
            .hand(P0, &[RAISE_THE_ALARM, SHOCK, SHOCK, UNSUMMON]),
        P0,
    )
    .build();
    let nadier = bf(&s, P0, &NADIER_AGENT_OF_THE_DUSKENEL);
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let soldier = named(&s, P0, "Soldier Token")[0];
    let s = settle(&play(&s, P0, &SHOCK, vec![obj(soldier)]));
    assert_eq!(plus_counters(&s, nadier), 1);
    let s = settle(&play(&s, P0, &SHOCK, vec![obj(bf(&s, P0, &GRIZZLY_BEARS))]));
    assert_eq!(plus_counters(&s, nadier), 1, "not a token");
    // Bounced, it isn't dying, but it leaves.
    let s = settle(&play(&s, P0, &UNSUMMON, vec![obj(nadier)]));
    assert_eq!(named(&s, P0, "Elf Warrior Token").len(), 4);
}

#[test]
fn necrotic_hex_makes_six_zombies_whatever_was_sacrificed() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LLANOWAR_ELVES; 7])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SOL_RING])
            .hand(P0, &[NECROTIC_HEX]),
        P0,
    )
    .build();
    let elves = s.find_all_on_battlefield(P0, &LLANOWAR_ELVES);
    let s = play(&s, P0, &NECROTIC_HEX, vec![]);
    let s = choose(&s, P0, elves[..6].to_vec());
    assert_eq!(
        s.find_all_on_battlefield(P0, &LLANOWAR_ELVES),
        vec![elves[6]]
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
    let zombies = named(&s, P0, "Zombie Token");
    assert_eq!(zombies.len(), 6);
    assert!(zombies.iter().all(|z| s.object(*z).unwrap().tapped));
}

#[test]
fn nightshade_harvester_punishes_only_the_opponents_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTSHADE_HARVESTER])
        .hand(P0, &[FOREST])
        .build();
    let own = play_land(&s, P0, &FOREST);
    assert!(own.stack.is_empty());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NIGHTSHADE_HARVESTER])
        .hand(P1, &[FOREST])
        .build();
    let s = resolve_top(&play_land(&s, P1, &FOREST));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
    assert_eq!(pt(&s, bf(&s, P0, &NIGHTSHADE_HARVESTER)), (3, 3));
}

fn reaver_position() -> GameState {
    Scenario::new()
        .battlefield(P0, &[PLAGUE_REAVER, GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[HILL_GIANT, TORMODS_CRYPT])
        .hand(P0, &[FOREST, SWAMP])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build()
}

fn hand_over_the_reaver(s: &GameState) -> GameState {
    let payment = Payment {
        additional: s
            .player(P0)
            .hand
            .iter()
            .map(|c| AdditionalCost::Discard(*c))
            .collect(),
        ..Payment::from_pool()
    };
    let reaver = bf(s, P0, &PLAGUE_REAVER);
    let i = ability_index(s, reaver, "Discard two cards");
    let go = |target, payment| activate(s, P0, reaver, i, vec![Target::Player(target)], payment);
    assert!(go(P0, payment.clone()).is_err(), "an opponent");
    let mut one = payment.clone();
    one.additional.pop();
    assert!(go(P1, one).is_err(), "two cards");
    resolve_top(&go(P1, payment).unwrap())
}

#[test]
fn plague_reaver_eats_your_other_creatures() {
    let s = through_end_step(&reaver_position());
    assert!(s.find_on_battlefield(P0, &PLAGUE_REAVER).is_some());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// It comes back for the opponent in their upkeep, and then eats theirs.
#[test]
fn plague_reaver_is_handed_to_the_opponent() {
    let s = hand_over_the_reaver(&reaver_position());
    assert!(s.find_in_graveyard(P0, &PLAGUE_REAVER).is_some());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = settle(&to_upkeep_trigger(&s));
    assert_eq!(s.turn.active_player, P1);
    let reaver = bf(&s, P1, &PLAGUE_REAVER);
    assert_eq!(s.object(reaver).unwrap().owner, P0);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &PLAGUE_REAVER).is_some());
}

#[test]
fn plague_reaver_gone_from_the_graveyard_stays_gone() {
    let s = hand_over_the_reaver(&reaver_position());
    let s = act(&s, GameAction::pass(P0));
    let crypt = bf(&s, P1, &TORMODS_CRYPT);
    let i = ability_index(&s, crypt, "Exile target player's graveyard");
    let s = activate(
        &s,
        P1,
        crypt,
        i,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    exiled(&s, &PLAGUE_REAVER);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    exiled(&s, &PLAGUE_REAVER);
}

#[test]
fn pride_of_the_perfect_pumps_your_elves() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIDE_OF_THE_PERFECT, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &LLANOWAR_ELVES)), (3, 1));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &LLANOWAR_ELVES)), (1, 1));
}

/// The creature arrives on your side, untapped and not attacking.
#[test]
fn rakshasa_debaser_takes_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKSHASA_DEBASER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT, FOREST])
        .build();
    let debaser = bf(&s, P0, &RAKSHASA_DEBASER);
    let s = attack(&to_declare_attackers(&s), P0, &[debaser], P1);
    for wrong in [
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
        s.find_in_graveyard(P1, &FOREST).unwrap(),
    ] {
        let targets = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(wrong)],
        };
        assert!(apply(&s, targets, &ApplyFlags::NONE).is_err());
    }
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    let giant = s.object(bf(&s, P0, &HILL_GIANT)).unwrap();
    assert!(!giant.tapped && !giant.is_attacking());
    assert_eq!(giant.owner, P1);
}

#[test]
fn sengir_grows_by_two_for_each_other_creature() {
    let s = with_murder(&[SENGIR_THE_DARK_BARON, GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[SHOCK])
        .build();
    let s = settle(&murder(&s, &GRIZZLY_BEARS));
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = settle(&play(&s, P0, &SHOCK, vec![obj(elves)]));
    let sengir = bf(&s, P0, &SENGIR_THE_DARK_BARON);
    assert_eq!(pt(&s, sengir), (8, 8));
}

/// Only a third player keeps the game going to see it: the life that player
/// had as the turn began, whatever they gained and lost since.
#[test]
fn sengir_gains_the_life_the_loser_began_the_turn_with() {
    let s = plenty(
        Scenario::new()
            .players(3)
            .battlefield(P0, &[SENGIR_THE_DARK_BARON])
            .life(P1, 5)
            .life(PlayerId(2), 9)
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
            .hand(P0, &[HEALING_SALVE]),
        P0,
    )
    .build();
    let bolt = |s: &GameState, to| settle(&play(s, P0, &LIGHTNING_BOLT, vec![Target::Player(to)]));
    let s = bolt(&s, PlayerId(2));
    let s = act(
        &s,
        GameAction::cast(P0, s.find_in_hand(P0, &HEALING_SALVE).unwrap())
            .mode(Some(0))
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 8);
    let s = bolt(&bolt(&s, P1), P1);
    assert_eq!(s.player(P1).life, 2);
    assert_eq!(s.player(P0).life, 20);
    let s = Scenario::new().hand(P0, &[LIGHTNING_BOLT]).add_to(&s);
    let s = bolt(&s, P1);
    assert_eq!(s.player(P0).life, 25);
}

fn szats_will(mine: Scenario, modes: Vec<usize>) -> Result<GameState, InvalidAction> {
    let s = plenty(mine.hand(P0, &[SZATS_WILL]), P0).build();
    let cast = GameAction::cast(P0, s.find_in_hand(P0, &SZATS_WILL).unwrap())
        .payment(Payment::from_pool());
    let cast = match modes[..] {
        [one] => cast.mode(one),
        _ => cast.modes(modes),
    };
    apply(&s, cast.build(), &ApplyFlags::NONE)
}

/// The opponent chooses among those tied for the greatest power.
#[test]
fn szats_will_takes_a_strongest_creature() {
    let mine = || {
        Scenario::new()
            .battlefield(P0, &[SERRA_ANGEL])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, HILL_GIANT])
    };
    // No commander, not both.
    assert!(szats_will(mine(), vec![0, 1]).is_err());
    let s = resolve_top(&szats_will(mine(), vec![0]).unwrap());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giants = s.find_all_on_battlefield(P1, &HILL_GIANT);
    let weaker = GameAction::ChooseObjects {
        player: P1,
        objects: vec![bears],
    };
    assert!(apply(&s, weaker, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P1, vec![giants[1]]);
    assert_eq!(s.find_all_on_battlefield(P1, &HILL_GIANT), vec![giants[0]]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Tarmogoyf's power is what it was in the graveyard: three card types
/// there (creature, instant, land), none once they're exiled.
#[test]
fn szats_will_counts_power_as_it_was_in_the_graveyard() {
    let mine = Scenario::new().graveyard(P1, &[TARMOGOYF, LLANOWAR_ELVES, SHOCK, FOREST]);
    let s = resolve_top(&szats_will(mine, vec![1]).unwrap());
    assert!(s.player(P1).graveyard.is_empty());
    exiled(&s, &SHOCK);
    let thrulls = named(&s, P0, "Thrull Token");
    assert_eq!(thrulls.len(), 3);
    assert_eq!(pt(&s, thrulls[0]), (0, 1));
    // Your own graveyard is left alone, and no creature card is no Thrull.
    let mine = Scenario::new()
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[SHOCK]);
    let s = resolve_top(&szats_will(mine, vec![1]).unwrap());
    assert!(s.player(P1).graveyard.is_empty());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(named(&s, P0, "Thrull Token").is_empty());
}

#[test]
fn tormod_makes_one_zombie_for_all_that_leave_at_once() {
    let position = |whose| {
        let s = Scenario::new()
            .battlefield(P0, &[TORMOD_THE_DESECRATOR, TORMODS_CRYPT])
            .graveyard(whose, &[SHOCK, FOREST])
            .build();
        let crypt = bf(&s, P0, &TORMODS_CRYPT);
        let i = ability_index(&s, crypt, "Exile target player's graveyard");
        let paid = Payment::from_pool();
        let s = activate(&s, P0, crypt, i, vec![Target::Player(whose)], paid).unwrap();
        settle(&s)
    };
    let zombies = named(&position(P0), P0, "Zombie Token");
    assert_eq!(zombies.len(), 1);
    assert!(position(P0).object(zombies[0]).unwrap().tapped);
    assert!(named(&position(P1), P0, "Zombie Token").is_empty());
}

/// "You" is the Aura's controller: the opponent's creature can't attack them
/// or their planeswalkers, and yours can still attack the opponent.
#[test]
fn vow_of_torment_keeps_the_creature_off_its_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[JACE_BELEREN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &VOW_OF_TORMENT, P1, &GRIZZLY_BEARS)
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Menace));
    let jace = bf(&s, P0, &JACE_BELEREN);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_ok());
    let at_jace = |attacker| {
        let declaration = AttackDeclaration {
            attacker,
            target: AttackTarget::Planeswalker(jace),
        };
        let action = GameAction::declare_attackers(P1, vec![declaration]).build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(at_jace(bears).is_err());
    assert!(at_jace(giant).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &VOW_OF_TORMENT, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&to_declare_attackers(&s), P0, &[bears], P1).is_ok());
}

// ----- Opposition Agent -----

/// Rulings: its controller finds the card for the opponent, who exiles it;
/// the rest of the spell still happens; the exiled card is played with the
/// normal timing, for mana of any color.
#[test]
fn opposition_agent_takes_what_an_opponent_searches_for() {
    let s = Scenario::new()
        .battlefield(P1, &[OPPOSITION_AGENT])
        .hand(P0, &[DEMONIC_TUTOR])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let s = play(&s, P0, &DEMONIC_TUTOR, vec![]);
    assert_eq!(s.decides_for(P0), P1);
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(s.decides_for(P0), P0);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.exile.len(), 1);
    let s = act(&s, GameAction::PassPriority { player: P0 });
    let target = vec![Target::Player(P0)];
    let s = cast_from(&s, P1, s.exile[0], target, Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 18);
}

/// Its controller also decides whether the opponent casts a card "while
/// you're searching your library", and searches again after it.
#[test]
fn opposition_agent_and_a_card_cast_while_searching() {
    let s = Scenario::new()
        .battlefield(P1, &[OPPOSITION_AGENT])
        .hand(P0, &[RAMPANT_GROWTH])
        .library(P0, &[PANGLACIAL_WURM, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 9)
        .build();
    let s = play(&s, P0, &RAMPANT_GROWTH, vec![]);
    assert_eq!(s.decides_for(P0), P1);
    let wurm = find_in_library(&s, P0, &PANGLACIAL_WURM).unwrap();
    let s = cast_from(&s, P0, wurm, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.decides_for(P0), P1, "still searching");
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.decides_for(P0), P0);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert_eq!(s.exile.len(), 1);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &PANGLACIAL_WURM).is_some());
}

#[test]
fn feast_of_succession_kills_and_crowns() {
    let s = Scenario::new()
        .hand(P0, &[FEAST_OF_SUCCESSION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, SHIVAN_DRAGON])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = play(&s, P0, &FEAST_OF_SUCCESSION, vec![]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(pt(&s, bf(&s, P1, &SHIVAN_DRAGON)), (1, 1));
    assert_eq!(s.monarch, Some(P0));
}
