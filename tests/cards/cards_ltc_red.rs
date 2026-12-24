//! The Lord of the Rings Commander (LTC) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The player's tokens of that name (rule 111.4: "Food Token").
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == format!("{name} Token"))
        .collect()
}

/// A free creature spell with these types.
fn free_creature(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        types,
        power,
        toughness,
    )
}

fn cast_free(s: &GameState, player: PlayerId, name: &str) -> GameState {
    cast(
        s,
        player,
        &OracleId::new(format!("test-{name}")),
        vec![],
        Payment::default(),
    )
}

fn call_for_aid(more: Scenario) -> GameState {
    let s = plenty(more, P0)
        .hand(P0, &[CALL_FOR_AID])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    settle(&cast(
        &s,
        P0,
        &CALL_FOR_AID,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ))
}

/// Call for Aid: all their creatures, untapped and hasty, until end of turn;
/// that player can't be attacked, by any of your creatures.
#[test]
fn call_for_aid_takes_all_their_creatures_but_cant_attack_them() {
    let s = call_for_aid(
        Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .card_in_hand(
                P0,
                free_creature("Late", &["Goblin"], 1, 1).with_keywords(&[Keyword::Haste]),
            ),
    );
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Haste) && s.has_keyword(giant, Keyword::Haste));
    let s = settle(&cast_free(&s, P0, "Late"));
    let late = bf(&s, P0, &OracleId::new("test-Late"));
    for id in [bears, giant, bf(&s, P0, &SAVANNAH_LIONS), late] {
        assert!(s.cant_attack_player(id, P1), "{id:?}");
    }
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Call for Aid: the player can't be attacked, but their planeswalker can.
#[test]
fn call_for_aid_lets_you_attack_their_planeswalker() {
    let s = call_for_aid(Scenario::new().battlefield(P1, &[CHANDRA_NALAAR]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
    let at = |target: AttackTarget| {
        let attack = AttackDeclaration {
            attacker: bears,
            target,
        };
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![attack]).build(),
            &ApplyFlags::NONE,
        )
    };
    let chandra = bf(&s, P1, &CHANDRA_NALAAR);
    assert!(at(AttackTarget::Planeswalker(chandra)).is_ok());
}

/// Call for Aid's rulings: you can't sacrifice those creatures, to a cost or
/// an effect; told to sacrifice a creature, you sacrifice another.
#[test]
fn call_for_aid_keeps_you_from_sacrificing_them() {
    let edict = |who: PlayerRef| {
        CardDefinition::instant(OracleId::new("test-edict"), "Edict", "{0}").spell(
            vec![],
            Effect::PlayerSacrifices {
                player: who,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
    };
    let id = OracleId::new("test-edict");
    let s = call_for_aid(
        Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS])
            .hand(P0, &[VILLAGE_RITES])
            .card_in_hand(P0, edict(PlayerRef::Controller))
            .card_in_hand(P0, edict(PlayerRef::Controller)),
    );
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert!(try_cast(&s, P0, &VILLAGE_RITES, vec![], sacrificing(bears)).is_err());
    assert!(try_cast(&s, P0, &VILLAGE_RITES, vec![], sacrificing(lions)).is_ok());
    let s = settle(&cast(&s, P0, &id, vec![], Payment::default()));
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    let s = settle(&cast(&s, P0, &id, vec![], Payment::default()));
    assert!(s.pending.is_none());
    assert_eq!(s.creatures_controlled_by(P0).len(), 2);
}

/// Cavern-Hoard Dragon costs {1} less for each artifact the opponent
/// controls, down to {R}{R}; yours don't count.
#[test]
fn cavern_hoard_dragon_costs_less_for_their_artifacts() {
    let castable = |theirs: usize, generic: u32| {
        let s = Scenario::new()
            .hand(P0, &[CAVERN_HOARD_DRAGON])
            .battlefield(P0, &[DARKSTEEL_INGOT])
            .battlefield(P1, &vec![SOL_RING; theirs])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, generic)
            .build();
        try_cast(&s, P0, &CAVERN_HOARD_DRAGON, vec![], Payment::from_pool()).is_ok()
    };
    assert!(castable(0, 7) && !castable(0, 6));
    assert!(castable(3, 4) && !castable(3, 3));
    assert!(castable(7, 0) && castable(9, 0));
}

/// Cavern-Hoard Dragon: a Treasure for each artifact the damaged player
/// controls as the ability resolves.
#[test]
fn cavern_hoard_dragon_makes_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVERN_HOARD_DRAGON, DARKSTEEL_INGOT])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER])
        .build();
    let dragon = bf(&s, P0, &CAVERN_HOARD_DRAGON);
    for k in [Keyword::Flying, Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(dragon, k));
    }
    let s = settle(&hit_unblocked(&s, dragon));
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(tokens(&s, P0, "Treasure").len(), 2);
    assert!(tokens(&s, P1, "Treasure").is_empty());
}

/// Gimli of the Glittering Caves: a counter for another legendary creature
/// of yours; a Treasure each time he connects, twice with double strike.
#[test]
fn gimli_of_the_glittering_caves_grows_and_digs() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[GIMLI_OF_THE_GLITTERING_CAVES])
        .hand(P0, &[ISAMARU_HOUND_OF_KONDA, SAVANNAH_LIONS])
        .build();
    let gimli = bf(&s, P0, &GIMLI_OF_THE_GLITTERING_CAVES);
    let play =
        |s: &GameState, card: &OracleId| settle(&cast(s, P0, card, vec![], Payment::from_pool()));
    let s = play(&s, &SAVANNAH_LIONS);
    assert_eq!(plus_ones(&s, gimli), 0);
    let s = play(&s, &ISAMARU_HOUND_OF_KONDA);
    assert_eq!(plus_ones(&s, gimli), 1);
    let s = attack(&to_declare_attackers(&s), P0, &[gimli], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(tokens(&s, P0, "Treasure").len(), 2);
    // Himself entering doesn't count.
    let (s, gimli) = cast_creature(&GIMLI_OF_THE_GLITTERING_CAVES, "{2}{R}");
    assert_eq!(plus_ones(&s, gimli), 0);
}

/// Orcish Siegemaster: trample for itself and your other Orcs and Goblins;
/// +X/+0 for the greatest power among your creatures as it attacks.
#[test]
fn orcish_siegemaster_leads_the_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORCISH_SIEGEMASTER, HILL_GIANT, GOBLIN_PIKER])
        .battlefield(P1, &[GOBLIN_PIKER, SERRA_ANGEL])
        .permanent(P0, free_creature("Orc", &["Orc"], 1, 1))
        .build();
    let master = bf(&s, P0, &ORCISH_SIEGEMASTER);
    let trample = |id| s.has_keyword(id, Keyword::Trample);
    assert!(trample(master) && trample(bf(&s, P0, &GOBLIN_PIKER)));
    assert!(trample(bf(&s, P0, &OracleId::new("test-Orc"))));
    assert!(!trample(bf(&s, P0, &HILL_GIANT)) && !trample(bf(&s, P1, &GOBLIN_PIKER)));
    let s = settle(&attack(&s, P0, &[master], P1));
    assert_eq!(pt(&s, master), (3, 5));
}

fn cycle_mammoth(x: u32, mana: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[RAMPAGING_WAR_MAMMOTH])
        .battlefield(P0, &[DARKSTEEL_INGOT])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER, LEONIN_SCIMITAR, BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, mana)
        .build();
    let card = s.find_in_hand(P0, &RAMPAGING_WAR_MAMMOTH).unwrap();
    let i = ability_index(&s, card, "Cycling");
    activate_x(&s, P0, card, i, vec![], Payment::from_pool(), x).unwrap()
}

/// Rampaging War Mammoth: cycled for X, it destroys up to X target
/// artifacts, then you draw.
#[test]
fn rampaging_war_mammoth_destroys_up_to_x_artifacts_when_cycled() {
    let s = cycle_mammoth(2, 5);
    let ring = bf(&s, P1, &SOL_RING);
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let scimitar = bf(&s, P1, &LEONIN_SCIMITAR);
    let try_targets = |targets: Vec<ObjectId>| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: targets.into_iter().map(Target::Object).collect(),
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(
        try_targets(vec![ring, thopter, scimitar]).is_err(),
        "X is 2"
    );
    assert!(try_targets(vec![bf(&s, P1, &BEAR_CUB)]).is_err());
    let two = settle(&try_targets(vec![ring, thopter]).unwrap());
    assert_eq!(two.player(P1).graveyard.len(), 2);
    assert_eq!(two.player(P0).hand.len(), 1);
    let one = settle(&try_targets(vec![scimitar]).unwrap());
    assert_eq!(one.player(P1).graveyard.len(), 1);
}

/// Rampaging War Mammoth's ruling: with X = 0 nothing is destroyed; you
/// still draw.
#[test]
fn rampaging_war_mammoth_cycled_for_zero() {
    let mut s = cycle_mammoth(0, 3);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![]);
    }
    let s = settle(&s);
    assert!(s.pending.is_none() && s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1);
}
