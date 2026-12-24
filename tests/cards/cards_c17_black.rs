//! Commander 2017 (C17): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn creature(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    let id = OracleId::new(format!("test-{name}"));
    CardDefinition::creature(id, name, "{0}", types, power, toughness)
}

/// A free instant with this effect.
fn trick(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    let id = OracleId::new(format!("test-{name}"));
    CardDefinition::instant(id, name, "{0}").spell(targets, effect)
}

fn kill() -> CardDefinition {
    trick(
        "Kill",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn kill_all() -> CardDefinition {
    trick(
        "End",
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    )
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} isn't on {player:?}'s battlefield"))
}

/// Casts the card for free and resolves it.
fn play_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_in_hand_named(player, name).unwrap();
    resolve_top(&cast_from(s, player, id, targets, Payment::default()).unwrap())
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// Bloodline Necromancer: a Vampire or Wizard creature card from your
/// graveyard, or not ("you may").
#[test]
fn bloodline_necromancer_returns_a_vampire_or_wizard() {
    let s = Scenario::new()
        .hand(P0, &[BLOODLINE_NECROMANCER])
        .mana(P0, ManaType::Black, 5)
        .card_in_graveyard(P0, creature("Bat", &["Vampire"], 1, 1))
        .card_in_graveyard(P0, creature("Sage", &["Wizard"], 1, 1))
        .card_in_graveyard(P0, creature("Ox", &["Ox"], 1, 1))
        .card_in_graveyard(P1, creature("Lord", &["Vampire"], 1, 1))
        .build();
    let s = play(&s, P0, &BLOODLINE_NECROMANCER, vec![]);
    let Some(Decision::TriggerTargets { .. }) = &s.pending else {
        panic!("expected the target, got {:?}", s.pending)
    };
    let at = |player, name| s.find_in_graveyard_named(player, name).unwrap();
    for wrong in [at(P0, "Ox"), at(P1, "Lord")] {
        let targets = vec![Target::Object(wrong)];
        let action = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    for name in ["Bat", "Sage"] {
        let asked = resolve_top(&choose_targets(&s, P0, vec![Target::Object(at(P0, name))]));
        let yes = option(&asked, P0, 1);
        assert!(yes.find_on_battlefield_named(P0, name).is_some());
        let no = option(&asked, P0, 0);
        assert!(no.find_on_battlefield_named(P0, name).is_none());
    }
}

/// Boneyard Scourge: pay {1}{B} as another Dragon of yours dies and it
/// comes back; decline and it stays.
#[test]
fn boneyard_scourge_returns_as_a_dragon_dies() {
    let s = Scenario::new()
        .graveyard(P0, &[BONEYARD_SCOURGE])
        .permanent(P0, creature("Wyrm", &["Dragon"], 4, 4))
        .permanent(P0, creature("Ox", &["Ox"], 1, 1))
        .permanent(P1, creature("Drake", &["Dragon"], 1, 1))
        .card_in_hand(P0, kill())
        .mana(P0, ManaType::Black, 2)
        .build();
    let kill = |player, name| {
        play_named(
            &s,
            P0,
            "Kill",
            vec![Target::Object(named(&s, player, name))],
        )
    };
    assert!(kill(P0, "Ox").stack.is_empty(), "not a Dragon");
    assert!(kill(P1, "Drake").stack.is_empty(), "not yours");
    let asked = resolve_top(&kill(P0, "Wyrm"));
    let yes = pay(&asked, P0, Some(Payment::from_pool()));
    assert!(yes.find_on_battlefield(P0, &BONEYARD_SCOURGE).is_some());
    let no = pay(&asked, P0, None);
    assert!(no.find_in_graveyard(P0, &BONEYARD_SCOURGE).is_some());
}

/// Rulings: dying together with another Dragon it doesn't trigger, and one
/// that has left the graveyard by then isn't returned.
#[test]
fn boneyard_scourge_must_be_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BONEYARD_SCOURGE])
        .permanent(P0, creature("Wyrm", &["Dragon"], 4, 4))
        .card_in_hand(P0, kill_all())
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = play_named(&s, P0, "End", vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());

    let s = Scenario::new()
        .graveyard(P0, &[BONEYARD_SCOURGE])
        .permanent(P0, creature("Wyrm", &["Dragon"], 4, 4))
        .card_in_hand(P0, kill())
        .card_in_hand(
            P0,
            trick(
                "Sweep",
                vec![],
                Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
            ),
        )
        .mana(P0, ManaType::Black, 2)
        .build();
    let wyrm = named(&s, P0, "Wyrm");
    let s = play_named(&s, P0, "Kill", vec![Target::Object(wyrm)]);
    let s = resolve_top(&play_named(&s, P0, "Sweep", vec![]));
    let s = if s.pending.is_some() {
        pay(&s, P0, Some(Payment::from_pool()))
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &BONEYARD_SCOURGE).is_none());
}

/// Curse of Disturbance: the Zombie is yours, and an opponent attacking you
/// under your own Curse makes one too.
#[test]
fn curse_of_disturbance_makes_zombies() {
    for (enchanted, attacker, made) in [(P1, P0, (1, 0)), (P0, P1, (1, 1))] {
        let s = Scenario::new()
            .hand(P0, &[CURSE_OF_DISTURBANCE])
            .mana(P0, ManaType::Black, 3)
            .permanent(attacker, creature("Ox", &["Ox"], 1, 1))
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = play(
            &s,
            P0,
            &CURSE_OF_DISTURBANCE,
            vec![Target::Player(enchanted)],
        );
        let s = advance_until(&s, |s| {
            s.pending == Some(Decision::DeclareAttackers { player: attacker })
        });
        let ox = named(&s, attacker, "Ox");
        let s = resolve_top(&attack(&s, attacker, &[ox], enchanted));
        let count = (
            tokens(&s, P0, "Zombie Token"),
            tokens(&s, P1, "Zombie Token"),
        );
        assert_eq!(count, made);
        let zombie = named(&s, P0, "Zombie Token");
        assert_eq!(pt(&s, zombie), (2, 2));
    }
}

/// Kheru Mind-Eater: the damaged player chooses the card; you may look at
/// it from then on, and play it, for its costs, while the creature stays.
#[test]
fn kheru_mind_eater_steals_from_the_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[KHERU_MIND_EATER])
        .hand(P1, &[FOREST, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .battlefield(P0, &[MOUNTAIN])
        .card_in_hand(P0, kill())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let eater = bf(&s, P0, &KHERU_MIND_EATER);
    let s = resolve_top(&hit_unblocked(&s, eater));
    let Some(Decision::EffectChoice { player: P1, .. }) = &s.pending else {
        panic!("expected their choice, got {:?}", s.pending)
    };
    let pick = |card: &OracleId| {
        let id = s.find_in_hand(P1, card).unwrap();
        choose(&s, P1, vec![id])
    };
    let bolted = pick(&LIGHTNING_BOLT);
    let bolt = exiled(&bolted, &LIGHTNING_BOLT);
    assert!(bolted.object(bolt).unwrap().face_down);
    assert!(bolted.visible_to(bolt, P0) && !bolted.visible_to(bolt, P1));
    let mountain = bf(&bolted, P0, &MOUNTAIN);
    let face = vec![Target::Player(P1)];
    assert!(
        cast_from(&bolted, P0, bolt, face.clone(), Payment::default()).is_err(),
        "not for free"
    );
    let cast = cast_from(&bolted, P0, bolt, face.clone(), Payment::tap(&[mountain])).unwrap();
    assert_eq!(resolve_top(&cast).player(P1).life, 16);
    // The creature gone, the card is lost.
    let gone = play_named(&bolted, P0, "Kill", vec![Target::Object(eater)]);
    assert!(cast_from(&gone, P0, bolt, face, Payment::tap(&[mountain])).is_err());
    assert!(
        gone.visible_to(bolt, P0),
        "you've been allowed to look (406.3)"
    );
    // A land, as your land play.
    let landed = pick(&FOREST);
    let land = exiled(&landed, &FOREST);
    let landed = advance_until(&landed, |s| s.turn.step == Step::PostcombatMain);
    let landed = act(&landed, GameAction::play_land(P0, land).build());
    assert!(landed.find_on_battlefield(P0, &FOREST).is_some());
}

/// Ruling: a player who gains control of Kheru Mind-Eater sees the cards
/// already exiled with it and may play them.
#[test]
fn kheru_mind_eater_serves_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[KHERU_MIND_EATER])
        .hand(P0, &[HARMLESS_OFFERING])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let eater = bf(&s, P0, &KHERU_MIND_EATER);
    let s = resolve_top(&hit_unblocked(&s, eater));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = Scenario::new().mana(P0, ManaType::Red, 3).add_to(&s);
    assert!(!s.visible_to(bolt, P1), "they exiled it face down");
    let s = give_away(&s, P0, eater);
    assert!(s.visible_to(bolt, P1));
    let s = act(&s, GameAction::pass(P0));
    let mountain = Payment::tap(&[bf(&s, P1, &MOUNTAIN)]);
    let s = cast_from(&s, P1, bolt, vec![Target::Player(P0)], mountain).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 17);
}

/// Kindred Dominance: every creature but those of the chosen type.
#[test]
fn kindred_dominance_leaves_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[KINDRED_DOMINANCE])
        .mana(P0, ManaType::Black, 7)
        .permanent(P0, creature("Ox", &["Ox"], 1, 1))
        .permanent(P0, creature("Elk", &["Elk"], 1, 1))
        .permanent(P1, creature("Yak", &["Ox", "Warrior"], 1, 1))
        .permanent(P1, creature("Hart", &["Elk"], 1, 1))
        .battlefield(P1, &[FOREST])
        .build();
    let s = name(&play(&s, P0, &KINDRED_DOMINANCE, vec![]), P0, "Ox");
    let mut left: Vec<&str> = s.permanents().map(|o| o.card.name.as_str()).collect();
    left.sort_unstable();
    assert_eq!(left, ["Forest", "Ox", "Yak"]);
}

/// New Blood: a Vampire is tapped to cast it; the creature is yours, and
/// the type you choose becomes Vampire in its type line and its text.
#[test]
fn new_blood_turns_a_creature_into_a_vampire() {
    let lord = creature("Lord", &["Elk", "Knight"], 2, 2).with_ability(Ability::anthem(
        ObjectFilter::creature().subtype("Elk").other(),
        1,
        1,
    ));
    let s = Scenario::new()
        .hand(P0, &[NEW_BLOOD])
        .mana(P0, ManaType::Black, 4)
        .permanent(P0, creature("Bat", &["Vampire"], 1, 1))
        .permanent(P0, creature("Hart", &["Elk"], 1, 1))
        .permanent(P1, lord)
        .build();
    let (bat, hart) = (named(&s, P0, "Bat"), named(&s, P0, "Hart"));
    let lord = named(&s, P1, "Lord");
    let blood = |tapped| {
        let target = vec![Target::Object(lord)];
        try_cast(&s, P0, &NEW_BLOOD, target, tapping(&[tapped]))
    };
    assert!(blood(hart).is_err(), "not a Vampire");
    let s = blood(bat).unwrap();
    assert!(s.object(bat).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!((pt(&s, hart), pt(&s, bat)), ((2, 2), (1, 1)));
    let elk = name(&s, P0, "Elk");
    assert_eq!(elk.object(lord).unwrap().controller, P0);
    assert_eq!((pt(&elk, hart), pt(&elk, bat)), ((1, 1), (2, 2)));
    let types = elk.characteristics(lord).unwrap().subtypes;
    assert_eq!(types, ["Vampire", "Knight"]);
    // Ruling: a type it doesn't have changes nothing, but it's still yours.
    let none = name(&s, P0, "Goblin");
    assert_eq!(none.object(lord).unwrap().controller, P0);
    assert_eq!(
        none.characteristics(lord).unwrap().subtypes,
        ["Elk", "Knight"]
    );
}

/// Patron of the Vein: its first ability sets off its last, which grows
/// every Vampire of yours, a token that can't be exiled or not.
#[test]
fn patron_of_the_vein_feeds_your_vampires() {
    let s = Scenario::new()
        .hand(P0, &[PATRON_OF_THE_VEIN])
        .mana(P0, ManaType::Black, 6)
        .permanent(P0, creature("Bat", &["Vampire"], 1, 1))
        .permanent(P0, creature("Ox", &["Ox"], 1, 1))
        .permanent(P1, creature("Elk", &["Elk"], 1, 1))
        .permanent(
            P1,
            CardDefinition::creature_token("Bird", &[], &["Bird"], 1, 1),
        )
        .card_in_hand(P0, kill())
        .build();
    let elk = named(&s, P1, "Elk");
    let s = play(&s, P0, &PATRON_OF_THE_VEIN, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Object(elk)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let ids = [
        bf(&s, P0, &PATRON_OF_THE_VEIN),
        named(&s, P0, "Bat"),
        named(&s, P0, "Ox"),
    ];
    assert_eq!(ids.map(|id| plus(&s, id)), [1, 1, 0]);
    let bird = s
        .permanents()
        .find(|o| o.card.is_token && o.controller == P1)
        .unwrap()
        .id;
    let s = resolve_top(&play_named(&s, P0, "Kill", vec![Target::Object(bird)]));
    assert_eq!(ids.map(|id| plus(&s, id)), [2, 2, 0]);
}

/// Ruling: dying together with an opponent's creature, Patron still
/// triggers, and the Vampires left get the counter.
#[test]
fn patron_of_the_vein_dies_with_their_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PATRON_OF_THE_VEIN])
        .permanent(
            P0,
            creature("Bat", &["Vampire"], 1, 1).with_keywords(&[Keyword::Indestructible]),
        )
        .permanent(P1, creature("Elk", &["Elk"], 1, 1))
        .card_in_hand(P0, kill_all())
        .build();
    let s = resolve_top(&play_named(&s, P0, "End", vec![]));
    assert_eq!(plus(&s, named(&s, P0, "Bat")), 1);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert!(s.find_in_graveyard(P0, &PATRON_OF_THE_VEIN).is_some());
}

/// Vindictive Lich: with one opponent, one mode of your choice.
#[test]
fn vindictive_lich_takes_one_mode_for_one_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[VINDICTIVE_LICH])
        .card_in_hand(P0, kill())
        .permanent(P1, creature("Elk", &["Elk"], 1, 1))
        .permanent(P1, creature("Ox", &["Ox"], 1, 1))
        .unknown_hand(P1, 3)
        .build();
    let lich = bf(&s, P0, &VINDICTIVE_LICH);
    let s = play_named(&s, P0, "Kill", vec![Target::Object(lich)]);
    let after = |mode| {
        let mut s = option(&s, P0, mode);
        assert!(
            !matches!(s.pending, Some(Decision::TriggerMode { .. })),
            "a second mode would need another opponent"
        );
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        }
        resolve_top(&s)
    };
    let sacrifice = after(0);
    let elk = named(&sacrifice, P1, "Elk");
    let sacrifice = choose(&sacrifice, P1, vec![elk]);
    assert!(sacrifice.find_on_battlefield_named(P1, "Elk").is_none());
    assert!(sacrifice.find_on_battlefield_named(P1, "Ox").is_some());
    let discard = after(1);
    let two = discard.player(P1).hand[..2].to_vec();
    assert_eq!(choose(&discard, P1, two).player(P1).hand.len(), 1);
    assert_eq!(after(2).player(P1).life, 15);
}
