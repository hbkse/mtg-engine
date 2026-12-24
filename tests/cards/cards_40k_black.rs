//! Behaviour tests for the black Warhammer 40,000 Commander (40K) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its Oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine::*;

/// Resolves the stack until it's empty or a player must choose.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// `player`'s permanents with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// A free instant with this effect.
fn instant(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(vec![], effect)
}

/// Casts the card with this name from the player's hand and resolves it.
fn cast_named(s: &GameState, player: PlayerId, name: &str) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    settle(&cast_from(s, player, card, vec![], Payment::from_pool()).unwrap())
}

/// Casts the card in the player's hand from the pool and resolves it, up to
/// the first choice.
fn cast_it(s: &GameState, player: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, player, card, targets, Payment::from_pool()))
}

/// Player 0 attacks with this creature; its attack triggers resolve, up to
/// the first choice.
fn attacks(s: &GameState, card: &OracleId) -> GameState {
    settle(&attack(s, P0, &[bf(s, P0, card)], P1))
}

fn attacking(player0: &[OracleId]) -> Scenario {
    Scenario::new()
        .battlefield(P0, player0)
        .step(Step::DeclareAttackers)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

fn unearthed(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_graveyard(P0, card).unwrap();
    let i = ability_index(s, id, "Unearth");
    settle(&activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap())
}

fn is_artifact(s: &GameState, id: ObjectId) -> bool {
    s.characteristics(id).unwrap().has_type(CardType::Artifact)
}

fn offered() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Offered),
        ..Payment::from_pool()
    }
}

/// Anrakyr the Traveller: an artifact spell from the hand or the graveyard,
/// for life equal to its mana value, nothing else; or none. Ruling: X is 0.
#[test]
fn anrakyr_casts_an_artifact_for_life() {
    let x_artifact = || CardDefinition::artifact(OracleId::new("test-x"), "Test Engine", "{X}{2}");
    let s = attacking(&[ANRAKYR_THE_TRAVELLER])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .card_in_graveyard(P0, x_artifact())
        .build();
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let engine = s.find_in_graveyard_named(P0, "Test Engine").unwrap();
    let s = attacks(&s, &ANRAKYR_THE_TRAVELLER);
    let refused = |a: GameAction| apply(&s, a, &ApplyFlags::default()).is_err();
    assert!(refused(GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears]
    }));
    // The card in hand.
    let t = choose(&s, P0, vec![ring]);
    assert!(cast_from(&t, P0, ring, vec![], Payment::from_pool()).is_err());
    let t = settle(&cast_from(&t, P0, ring, vec![], offered()).unwrap());
    assert_eq!(t.player(P0).life, 19);
    bf(&t, P0, &SOL_RING);
    // The card in the graveyard, with X = 0.
    let t = choose(&s, P0, vec![engine]);
    let with_x = |x| GameAction::cast(P0, engine).x(x).payment(offered()).build();
    assert!(apply(&t, with_x(1), &ApplyFlags::default()).is_err());
    let t = settle(&act(&t, with_x(0)));
    assert_eq!(t.player(P0).life, 18);
    assert!(t.find_on_battlefield_named(P0, "Test Engine").is_some());
    // Neither.
    let t = choose(&s, P0, vec![]);
    assert!(t.pending.is_none() && t.stack.is_empty());
    assert_eq!(t.player(P0).life, 20);
}

/// Arco-Flagellant: squad; can't block; pay 3 life for indestructible.
#[test]
fn arco_flagellant_brings_its_squad_and_cant_block() {
    let s = Scenario::new()
        .hand(P0, &[ARCO_FLAGELLANT])
        .mana(P0, ManaType::Black, 7)
        .build();
    let pay = Payment {
        additional: vec![AdditionalCost::Repeatable {
            instance: 0,
            times: 2,
        }],
        ..Payment::from_pool()
    };
    let s = settle(&cast(&s, P0, &ARCO_FLAGELLANT, vec![], pay));
    assert_eq!(named(&s, P0, "Arco-Flagellant").len(), 3);
    let s = settle(&use_ability(&s, P0, &ARCO_FLAGELLANT, "Pay 3 life", vec![]).unwrap());
    assert_eq!(s.player(P0).life, 17);
    let tough = named(&s, P0, "Arco-Flagellant")
        .into_iter()
        .filter(|id| s.has_keyword(*id, Keyword::Indestructible))
        .count();
    assert_eq!(tough, 1);

    let s = attacking(&[HILL_GIANT])
        .battlefield(P1, &[ARCO_FLAGELLANT, GRIZZLY_BEARS])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let block_with = |card: OracleId| try_declare_blocks(&s, P1, &[(bf(&s, P1, &card), giant)]);
    assert!(block_with(ARCO_FLAGELLANT).is_err());
    assert!(block_with(GRIZZLY_BEARS).is_ok());
}

/// Biotransference: creatures you control, and your creature cards and
/// spells, are artifacts too; casting an artifact spell costs 1 life and
/// makes a Necron Warrior.
#[test]
fn biotransference_makes_your_creatures_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[BIOTRANSFERENCE, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK, SOL_RING])
        .graveyard(P0, &[SERRA_ANGEL])
        .library(P0, &[SERRA_ANGEL])
        .exile(P0, &[SERRA_ANGEL])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(is_artifact(&s, giant));
    assert!(
        s.characteristics(giant)
            .unwrap()
            .has_type(CardType::Creature)
    );
    assert!(is_artifact(&s, s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap()));
    assert!(is_artifact(
        &s,
        s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap()
    ));
    assert!(is_artifact(
        &s,
        find_in_library(&s, P0, &SERRA_ANGEL).unwrap()
    ));
    assert!(is_artifact(&s, exiled(&s, &SERRA_ANGEL)));
    assert!(!is_artifact(&s, bf(&s, P1, &HILL_GIANT)));
    assert!(!is_artifact(
        &s,
        s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap()
    ));
    assert!(!is_artifact(&s, s.find_in_hand(P0, &SHOCK).unwrap()));

    // A creature spell is an artifact spell.
    let s = cast_it(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(s.player(P0).life, 19);
    let warriors = named(&s, P0, "Necron Warrior Token");
    assert_eq!(warriors.len(), 1);
    assert_eq!(pt(&s, warriors[0]), (2, 2));
    assert!(is_artifact(&s, warriors[0]));
    // A noncreature artifact spell counts, an instant doesn't.
    let s = cast_it(&s, P0, &SOL_RING, vec![]);
    let s = cast_it(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(named(&s, P0, "Necron Warrior Token").len(), 2);
}

/// Blight Grenade: destroys the target, then every creature gets -3/-3.
/// Ruling: with its target gone, it does nothing.
#[test]
fn blight_grenade_needs_its_target() {
    let s = Scenario::new()
        .hand(P0, &[BLIGHT_GRENADE, MURDER])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 8)
        .build();
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let done = cast_it(&s, P0, &BLIGHT_GRENADE, vec![angel]);
    assert_eq!(done.permanents().count(), 0);

    let s = cast(&s, P0, &BLIGHT_GRENADE, vec![angel], Payment::from_pool());
    let s = settle(&cast(&s, P0, &MURDER, vec![angel], Payment::from_pool()));
    assert_eq!(s.permanents().count(), 2);
}

/// Chronomancer: sacrifices another artifact to draw; unearthed, it has
/// haste and is exiled at the next end step.
#[test]
fn chronomancer_draws_and_unearths() {
    let s = Scenario::new()
        .battlefield(P0, &[CHRONOMANCER, SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 1)
        .build();
    let wizard = bf(&s, P0, &CHRONOMANCER);
    let i = ability_index(&s, wizard, "Draw a card");
    let with = |id| activate(&s, P0, wizard, i, vec![], sacrificing(id));
    assert!(with(wizard).is_err(), "another artifact");
    let s = settle(&with(bf(&s, P0, &SOL_RING)).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .graveyard(P0, &[CHRONOMANCER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = unearthed(&s, &CHRONOMANCER);
    assert!(s.has_keyword(bf(&s, P0, &CHRONOMANCER), Keyword::Haste));
    let s = through_end_step(&s);
    exiled(&s, &CHRONOMANCER);
}

/// Cryptek: another artifact creature you control that dies this turn comes
/// back tapped. Ruling: the ability only sets up the delayed trigger.
#[test]
fn cryptek_brings_back_what_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTEK, ORNITHOPTER, GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let on = |id| use_ability(&s, P0, &CRYPTEK, "Choose another", vec![Target::Object(id)]);
    assert!(on(bf(&s, P0, &CRYPTEK)).is_err());
    assert!(on(bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    assert!(on(bf(&s, P0, &SOL_RING)).is_err());
    assert!(on(bf(&s, P1, &ORNITHOPTER)).is_err());
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = settle(&on(thopter).unwrap());
    assert!(s.object(thopter).unwrap().is_on_battlefield());
    let s = cast_it(&s, P0, &SHOCK, vec![Target::Object(thopter)]);
    let back = bf(&s, P0, &ORNITHOPTER);
    assert_ne!(back, thopter);
    assert!(s.object(back).unwrap().tapped);
}

/// Flayed One: lifelink; mills three as it enters.
#[test]
fn flayed_one_mills_three() {
    let s = Scenario::new()
        .hand(P0, &[FLAYED_ONE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_it(&s, P0, &FLAYED_ONE, vec![]);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert!(s.has_keyword(bf(&s, P0, &FLAYED_ONE), Keyword::Lifelink));
}

/// Great Unclean One: the opponent loses 2 life, then a Plaguebearer comes if
/// they have less life than you by then.
#[test]
fn great_unclean_one_compares_life_after_the_loss() {
    for (mine, theirs, tokens) in [(20, 21, 1), (20, 22, 0), (10, 20, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[GREAT_UNCLEAN_ONE])
            .life(P0, mine)
            .life(P1, theirs)
            .build();
        let s = through_end_step(&s);
        assert_eq!(s.player(P1).life, theirs - 2);
        let found = named(&s, P0, "Plaguebearer of Nurgle");
        assert_eq!(found.len(), tokens, "{mine} against {theirs}");
        assert!(found.iter().all(|id| pt(&s, *id) == (1, 3)));
    }
}

/// Hexmark Destroyer: five creatures can't block it, six can.
#[test]
fn hexmark_destroyer_takes_six_blockers() {
    let s = attacking(&[HEXMARK_DESTROYER])
        .battlefield(P1, &[GRIZZLY_BEARS; 6])
        .build();
    let hexmark = bf(&s, P0, &HEXMARK_DESTROYER);
    let s = to_declare_blockers(&attack(&s, P0, &[hexmark], P1));
    let pairs: Vec<_> = s
        .find_all_on_battlefield(P1, &GRIZZLY_BEARS)
        .into_iter()
        .map(|b| (b, hexmark))
        .collect();
    assert!(try_declare_blocks(&s, P1, &pairs[..5]).is_err());
    assert!(try_declare_blocks(&s, P1, &pairs).is_ok());
}

/// Illuminor Szeras: {B} for each point of the sacrificed creature's mana
/// value; not itself.
#[test]
fn illuminor_szeras_turns_a_creature_into_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ILLUMINOR_SZERAS, HILL_GIANT])
        .build();
    let szeras = bf(&s, P0, &ILLUMINOR_SZERAS);
    let i = s
        .abilities_of(szeras)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let with = |id| activate(&s, P0, szeras, i, vec![], sacrificing(id));
    assert!(with(szeras).is_err());
    let s = with(bf(&s, P0, &HILL_GIANT)).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.total(), 4);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 4);
}

/// Imotekh the Stormlord: artifact cards leaving your graveyard together make
/// two Necron Warriors, once; +2/+2 and menace for another artifact creature
/// at the beginning of combat.
#[test]
fn imotekh_raises_two_warriors_and_leads_the_attack() {
    let exile_all = instant(
        "Sweep",
        Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
    );
    let build = |mine: &[OracleId], theirs: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[IMOTEKH_THE_STORMLORD, ORNITHOPTER, GRIZZLY_BEARS])
            .graveyard(P0, mine)
            .graveyard(P1, theirs)
            .card_in_hand(P0, exile_all.clone())
            .build()
    };
    let warriors = |s: &GameState| named(s, P0, "Necron Warrior Token").len();
    let s = cast_named(&build(&[SOL_RING, ORNITHOPTER], &[]), P0, "Sweep");
    assert_eq!(warriors(&s), 2);
    let s = cast_named(&build(&[GRIZZLY_BEARS], &[SOL_RING]), P0, "Sweep");
    assert_eq!(warriors(&s), 0);

    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(thopter)]));
    assert_eq!(pt(&s, thopter), (2, 4));
    assert!(s.has_keyword(thopter, Keyword::Menace));
}

/// Lokhust Heavy Destroyer: each player sacrifices a creature of their
/// choice. Ruling: it may be the Destroyer itself, unearthed or not.
#[test]
fn lokhust_heavy_destroyer_makes_each_player_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[LOKHUST_HEAVY_DESTROYER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast_it(&s, P0, &LOKHUST_HEAVY_DESTROYER, vec![]);
    let s = choose(&s, P0, vec![bf(&s, P0, &GRIZZLY_BEARS)]);
    let s = choose(&s, P1, vec![bf(&s, P1, &HILL_GIANT)]);
    bf(&s, P0, &LOKHUST_HEAVY_DESTROYER);
    bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(s.permanents().count(), 2);

    // Alone and unearthed, it goes to exile.
    let s = Scenario::new()
        .graveyard(P0, &[LOKHUST_HEAVY_DESTROYER])
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = unearthed(&s, &LOKHUST_HEAVY_DESTROYER);
    assert_eq!(s.permanents().count(), 0);
    exiled(&s, &LOKHUST_HEAVY_DESTROYER);
}

/// Lychguard: every legendary creature card comes back to the hand.
#[test]
fn lychguard_returns_legendary_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[LYCHGUARD])
        .graveyard(
            P0,
            &[ANRAKYR_THE_TRAVELLER, ILLUMINOR_SZERAS, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&use_ability(&s, P0, &LYCHGUARD, "Return all", vec![]).unwrap());
    assert!(s.find_in_hand(P0, &ANRAKYR_THE_TRAVELLER).is_some());
    assert!(s.find_in_hand(P0, &ILLUMINOR_SZERAS).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Mandate of Abaddon: destroys the creatures with less power than the chosen
/// one, on both sides, not those with as much.
#[test]
fn mandate_of_abaddon_destroys_the_weaker() {
    let s = Scenario::new()
        .hand(P0, &[MANDATE_OF_ABADDON])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, ORNITHOPTER, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let theirs = Target::Object(bf(&s, P1, &HILL_GIANT));
    assert!(
        try_cast(
            &s,
            P0,
            &MANDATE_OF_ABADDON,
            vec![theirs],
            Payment::from_pool()
        )
        .is_err()
    );
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    let s = cast_it(&s, P0, &MANDATE_OF_ABADDON, vec![giant]);
    bf(&s, P0, &HILL_GIANT);
    bf(&s, P1, &HILL_GIANT);
    bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(s.permanents().count(), 3);
}

/// Mortarion, Daemon Primarch: X up to the life lost this turn, whatever was
/// gained (ruling); each token is a 2/2 with menace.
#[test]
fn mortarion_pays_for_astartes() {
    let s = Scenario::new()
        .battlefield(P0, &[MORTARION_DAEMON_PRIMARCH, SWAMP, SWAMP, SWAMP, SWAMP])
        .card_in_hand(
            P0,
            instant(
                "Bleed",
                Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(3),
                    },
                    Effect::gain_life(2),
                ]),
            ),
        )
        .build();
    let s = through_end_step(&cast_named(&s, P0, "Bleed"));
    assert_eq!(s.player(P0).life, 19);
    let four = GameAction::ChooseOption {
        player: P0,
        option: 4,
    };
    assert!(apply(&s, four, &ApplyFlags::default()).is_err());
    let s = option(&s, P0, 3);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let declined = settle(&pay(&s, P0, None));
    assert!(named(&declined, P0, "Astartes Warrior Token").is_empty());
    let s = settle(&pay(&s, P0, Some(Payment::tap(&swamps[..3]))));
    let warriors = named(&s, P0, "Astartes Warrior Token");
    assert_eq!(warriors.len(), 3);
    assert!(s.has_keyword(warriors[0], Keyword::Menace));
}

/// Necron Deathmark: up to one creature destroyed; the target player mills
/// either way.
#[test]
fn necron_deathmark_destroys_and_mills() {
    let s = Scenario::new()
        .hand(P0, &[NECRON_DEATHMARK])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = cast_it(&s, P0, &NECRON_DEATHMARK, vec![]);
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let both = settle(&choose_targets(&s, P0, vec![angel, Target::Player(P1)]));
    assert!(both.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(both.player(P1).graveyard.len(), 4);
    let mill = vec![Target::Unchosen, Target::Player(P1)];
    let one = settle(&choose_targets(&s, P0, mill));
    bf(&one, P1, &SERRA_ANGEL);
    assert_eq!(one.player(P1).graveyard.len(), 3);
}

/// Necron Overlord: {X} and X untapped artifacts for X life; it's tapped for
/// {T}, so not for X too.
#[test]
fn necron_overlord_drains_for_x() {
    let s = Scenario::new()
        .battlefield(P0, &[NECRON_OVERLORD, SOL_RING, ORNITHOPTER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let lord = bf(&s, P0, &NECRON_OVERLORD);
    let i = ability_index(&s, lord, "loses X life");
    let with = |ids: &[ObjectId], x| {
        activate_x(&s, P0, lord, i, vec![Target::Player(P1)], tapping(ids), x)
    };
    let two = [bf(&s, P0, &SOL_RING), bf(&s, P0, &ORNITHOPTER)];
    assert!(with(&[two[0], two[1], lord], 3).is_err());
    assert!(with(&two, 1).is_err());
    let s = settle(&with(&two, 2).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Nurgle's Conscription: the creature enters tapped under your control and
/// the rest of that graveyard is exiled.
#[test]
fn nurgles_conscription_takes_one_and_exiles_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[NURGLES_CONSCRIPTION])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SERRA_ANGEL, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Black, 5)
        .build();
    let mine = Target::Object(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    assert!(
        try_cast(
            &s,
            P0,
            &NURGLES_CONSCRIPTION,
            vec![mine],
            Payment::from_pool()
        )
        .is_err()
    );
    let angel = Target::Object(s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap());
    let s = cast_it(&s, P0, &NURGLES_CONSCRIPTION, vec![angel]);
    assert!(s.object(bf(&s, P0, &SERRA_ANGEL)).unwrap().tapped);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Nurgle's Rot: only on an opponent's creature; when it dies, the Aura comes
/// back to the hand and a Plaguebearer comes.
#[test]
fn nurgles_rot_comes_back() {
    let s = Scenario::new()
        .hand(P0, &[NURGLES_ROT, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    assert!(try_cast(&s, P0, &NURGLES_ROT, vec![mine], Payment::from_pool()).is_err());
    let theirs = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = cast_it(&s, P0, &NURGLES_ROT, vec![theirs]);
    let s = cast_it(&s, P0, &SHOCK, vec![theirs]);
    assert!(s.find_in_hand(P0, &NURGLES_ROT).is_some());
    assert_eq!(named(&s, P0, "Plaguebearer of Nurgle").len(), 1);
}

/// Out of the Tombs: two more eon counters each upkeep, and that many cards
/// milled.
#[test]
fn out_of_the_tombs_mills_more_each_upkeep() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[OUT_OF_THE_TOMBS]), P0);
    let s = settle(&s);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 3 && s.turn.step == Step::Upkeep
    });
    assert_eq!(settle(&s).player(P0).graveyard.len(), 6);
}

/// Out of the Tombs: with an empty library each draw returns a creature card
/// instead (ruling: one for each card); without one, you lose.
#[test]
fn out_of_the_tombs_replaces_each_draw_from_an_empty_library() {
    let build = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[OUT_OF_THE_TOMBS])
            .graveyard(P0, graveyard)
            .card_in_hand(P0, instant("Study", Effect::draw(2)))
            .build();
        cast_named(&s, P0, "Study")
    };
    let s = build(&[GRIZZLY_BEARS, SERRA_ANGEL, HILL_GIANT, SOL_RING]);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(s.status, GameStatus::InProgress);
    bf(&s, P0, &SERRA_ANGEL);
    bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.player(P0).hand.is_empty());

    // The second draw finds no creature card.
    let s = build(&[GRIZZLY_BEARS, SOL_RING]);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_ne!(s.status, GameStatus::InProgress);
}

/// Plague Drone: an opponent's life gain becomes that much life loss; yours
/// doesn't.
#[test]
fn plague_drone_turns_life_gain_into_loss() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAGUE_DRONE, PLAGUE_DRONE])
        .card_in_hand(
            P0,
            instant(
                "Feast",
                Effect::GainLife {
                    player: PlayerRef::EachPlayer,
                    amount: Amount::Fixed(3),
                },
            ),
        )
        .build();
    let s = cast_named(&s, P0, "Feast");
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
}

/// Plasmancer: finds a basic Swamp, nothing else.
#[test]
fn plasmancer_finds_a_swamp() {
    let s = Scenario::new()
        .hand(P0, &[PLASMANCER])
        .library(P0, &[FOREST, SWAMP, SOL_RING])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast_it(&s, P0, &PLASMANCER, vec![]);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![forest],
    };
    assert!(apply(&s, wrong, &ApplyFlags::default()).is_err());
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

/// Poxwalkers: a spell cast from the graveyard brings it back tapped, one
/// from the hand doesn't. Their Number Is Legion, cast from there for X = 0,
/// is exiled as it resolves.
#[test]
fn poxwalkers_rise_for_a_spell_from_elsewhere() {
    let s = Scenario::new()
        .hand(P0, &[SOL_RING])
        .graveyard(P0, &[POXWALKERS, THEIR_NUMBER_IS_LEGION])
        .mana(P0, ManaType::Black, 5)
        .build();
    let hand = cast_it(&s, P0, &SOL_RING, vec![]);
    assert!(hand.find_in_graveyard(P0, &POXWALKERS).is_some());
    let legion = s.find_in_graveyard(P0, &THEIR_NUMBER_IS_LEGION).unwrap();
    let s = settle(&cast_from(&s, P0, legion, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(bf(&s, P0, &POXWALKERS)).unwrap().tapped);
    exiled(&s, &THEIR_NUMBER_IS_LEGION);
}

/// Primaris Eliminator: destroys a creature, or shrinks a player's creatures.
#[test]
fn primaris_eliminator_picks_its_round() {
    let s = Scenario::new()
        .hand(P0, &[PRIMARIS_ELIMINATOR])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = cast_it(&s, P0, &PRIMARIS_ELIMINATOR, vec![]);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let one = option(&s, P0, 0);
    let one = settle(&choose_targets(&one, P0, vec![Target::Object(angel)]));
    assert!(one.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    bf(&one, P1, &GRIZZLY_BEARS);
    let all = option(&s, P0, 1);
    let all = settle(&choose_targets(&all, P0, vec![Target::Player(P1)]));
    assert_eq!(pt(&all, angel), (2, 2));
    assert!(all.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(pt(&all, bf(&all, P0, &PRIMARIS_ELIMINATOR)), (3, 2));
}

/// Psychomancer: drains for itself and each other nontoken artifact of yours
/// destroyed or exiled from the battlefield; not for one bounced, a token,
/// or an opponent's.
#[test]
fn psychomancer_drains_for_lost_artifacts() {
    let all = || Objects::Matching(ObjectFilter::permanent());
    let build = |effect| {
        Scenario::new()
            .battlefield(P0, &[PSYCHOMANCER, SOL_RING, GRIZZLY_BEARS])
            .battlefield(P1, &[ORNITHOPTER])
            .card_in_hand(P0, instant("Wipe", effect))
            .build()
    };
    let target = |s: GameState| {
        let mut s = s;
        while s.pending.is_some() {
            s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
        }
        (s.player(P0).life, s.player(P1).life)
    };
    let wiped = |effect| target(cast_named(&build(effect), P0, "Wipe"));
    assert_eq!(wiped(Effect::Destroy(all())), (22, 18));
    assert_eq!(wiped(Effect::exile(all())), (22, 18));
    assert_eq!(wiped(Effect::ReturnToHand(all())), (20, 20));

    // A Necron Warrior token doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[PSYCHOMANCER])
        .hand(P0, &[ROYAL_WARDEN, SHOCK])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_it(&s, P0, &ROYAL_WARDEN, vec![]);
    let warrior = named(&s, P0, "Necron Warrior Token")[0];
    let s = cast_it(&s, P0, &SHOCK, vec![Target::Object(warrior)]);
    assert!(s.pending.is_none());
    assert_eq!(named(&s, P0, "Necron Warrior Token").len(), 1);
    assert_eq!(s.player(P1).life, 20);
}

/// Royal Warden: two tapped Necron Warriors, cast or unearthed.
#[test]
fn royal_warden_brings_two_tapped_warriors() {
    let s = Scenario::new()
        .hand(P0, &[ROYAL_WARDEN])
        .graveyard(P0, &[ROYAL_WARDEN])
        .mana(P0, ManaType::Black, 10)
        .build();
    let s = cast_it(&s, P0, &ROYAL_WARDEN, vec![]);
    let s = unearthed(&s, &ROYAL_WARDEN);
    let warriors = named(&s, P0, "Necron Warrior Token");
    assert_eq!(warriors.len(), 4);
    assert!(warriors.iter().all(|id| s.object(*id).unwrap().tapped));
}

/// Sanguinary Priest: 1 damage to any target as another creature of yours
/// dies, not an opponent's; with lifelink.
#[test]
fn sanguinary_priest_deals_damage_as_your_creatures_die() {
    let s = Scenario::new()
        .battlefield(P0, &[SANGUINARY_PRIEST, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_it(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))],
    );
    assert!(s.pending.is_none());
    let mine = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = cast_it(&s, P0, &SHOCK, vec![mine]);
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// Sautekh Immortal: a counter for each creature that died this turn.
#[test]
fn sautekh_immortal_counts_the_dead() {
    for died in [0, 3] {
        let s = Scenario::new()
            .hand(P0, &[SAUTEKH_IMMORTAL])
            .creatures_died_this_turn(died)
            .mana(P0, ManaType::Black, 3)
            .build();
        let s = cast_it(&s, P0, &SAUTEKH_IMMORTAL, vec![]);
        let n = 2 + died as i32;
        assert_eq!(pt(&s, bf(&s, P0, &SAUTEKH_IMMORTAL)), (n, n));
    }
}

/// Shard of the Nightbringer: half the opponent's life, rounded up, becomes
/// yours, only if you cast it.
#[test]
fn shard_of_the_nightbringer_takes_half_their_life() {
    let s = Scenario::new()
        .hand(P0, &[SHARD_OF_THE_NIGHTBRINGER])
        .life(P1, 15)
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = cast_it(&s, P0, &SHARD_OF_THE_NIGHTBRINGER, vec![]);
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (28, 7));

    let s = Scenario::new()
        .hand(P0, &[NURGLES_CONSCRIPTION])
        .graveyard(P1, &[SHARD_OF_THE_NIGHTBRINGER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let shard = s.find_in_graveyard(P1, &SHARD_OF_THE_NIGHTBRINGER).unwrap();
    let s = cast_it(&s, P0, &NURGLES_CONSCRIPTION, vec![Target::Object(shard)]);
    bf(&s, P0, &SHARD_OF_THE_NIGHTBRINGER);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
}

/// Shard of the Void Dragon: the opponent sacrifices a nonland permanent of
/// their choice; any player's artifact lost gives it two counters.
#[test]
fn shard_of_the_void_dragon_feeds_on_artifacts() {
    let s = attacking(&[SHARD_OF_THE_VOID_DRAGON])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS, FOREST])
        .build();
    let s = attacks(&s, &SHARD_OF_THE_VOID_DRAGON);
    let forest = GameAction::ChooseObjects {
        player: P1,
        objects: vec![bf(&s, P1, &FOREST)],
    };
    assert!(apply(&s, forest, &ApplyFlags::default()).is_err());
    let power = |s: &GameState| pt(s, bf(s, P0, &SHARD_OF_THE_VOID_DRAGON));
    let ring = settle(&choose(&s, P1, vec![bf(&s, P1, &SOL_RING)]));
    assert_eq!(power(&ring), (9, 9));
    let bears = settle(&choose(&s, P1, vec![bf(&s, P1, &GRIZZLY_BEARS)]));
    assert_eq!(power(&bears), (7, 7));

    // Exiled counts too, one trigger for each.
    let s = Scenario::new()
        .battlefield(P0, &[SHARD_OF_THE_VOID_DRAGON, SOL_RING])
        .battlefield(P1, &[ORNITHOPTER])
        .card_in_hand(
            P0,
            instant(
                "Melt",
                Effect::exile(Objects::Matching(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )),
            ),
        )
        .build();
    assert_eq!(power(&cast_named(&s, P0, "Melt")), (11, 11));
}

/// Skorpekh Destroyer: first strike as an artifact enters under your control,
/// itself included.
#[test]
fn skorpekh_destroyer_strikes_first_as_artifacts_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[SKORPEKH_DESTROYER])
        .hand(P0, &[SOL_RING, SKORPEKH_DESTROYER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let first = |s: &GameState| {
        s.find_all_on_battlefield(P0, &SKORPEKH_DESTROYER)
            .iter()
            .filter(|id| s.has_keyword(**id, Keyword::FirstStrike))
            .count()
    };
    let bears = cast_it(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(first(&bears), 0);
    let ring = cast_it(&s, P0, &SOL_RING, vec![]);
    assert_eq!(first(&ring), 1);
    let two = cast_it(&s, P0, &SKORPEKH_DESTROYER, vec![]);
    assert_eq!(first(&two), 2);
}

/// Skorpekh Lord: your other artifact creatures get +1/+0 and menace.
#[test]
fn skorpekh_lord_leads_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SKORPEKH_LORD, ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let mine = bf(&s, P0, &ORNITHOPTER);
    assert_eq!(pt(&s, mine), (1, 2));
    assert!(s.has_keyword(mine, Keyword::Menace));
    let lord = bf(&s, P0, &SKORPEKH_LORD);
    assert_eq!(pt(&s, lord), (3, 2));
    assert!(s.has_keyword(lord, Keyword::Menace));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &ORNITHOPTER)), (0, 2));
}

/// Sloppity Bilepiper: the next creature spell, and only that one, has
/// cascade. Ruling: with two activations it has it twice.
#[test]
fn sloppity_bilepiper_gives_the_next_creature_cascade() {
    let build = |pipers: usize| {
        let mut on = vec![SLOPPITY_BILEPIPER; pipers];
        on.extend([ORNITHOPTER, ORNITHOPTER]);
        Scenario::new()
            .battlefield(P0, &on)
            .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS, SHOCK])
            .library(P0, &[FOREST, SOL_RING, LIGHTNING_BOLT, FOREST])
            .mana(P0, ManaType::Colorless, 4)
            .mana(P0, ManaType::Red, 5)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let pipe = |s: &GameState, n: usize| {
        let piper = s.find_all_on_battlefield(P0, &SLOPPITY_BILEPIPER)[n];
        let thopter = bf(s, P0, &ORNITHOPTER);
        let i = ability_index(s, piper, "cascade");
        settle(&activate(s, P0, piper, i, vec![], sacrificing(thopter)).unwrap())
    };
    let triggers = |s: &GameState| s.stack.len() - 1;

    let s = pipe(&build(1), 0);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(triggers(&s), 0, "not a creature spell");
    let s = cast(&settle(&s), P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(triggers(&s), 1);
    let s = resolve_top(&s);
    let ring = exiled(&s, &SOL_RING);
    let s = settle(&cast_from(&s, P0, ring, vec![], free()).unwrap());
    bf(&s, P0, &SOL_RING);
    bf(&s, P0, &HILL_GIANT);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(triggers(&s), 0, "only the next one");

    let s = pipe(&pipe(&build(2), 0), 1);
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(triggers(&s), 2);
}

/// Szarekh, the Silent King: mills three; an artifact creature card among
/// them may go to the hand, no other artifact or creature.
#[test]
fn szarekh_takes_an_artifact_creature_from_the_milled() {
    let s = Scenario::new()
        .battlefield(P0, &[SZAREKH_THE_SILENT_KING])
        .library(P0, &[ORNITHOPTER, SOL_RING, GRIZZLY_BEARS, FOREST])
        .graveyard(P0, &[ORNITHOPTER])
        .step(Step::DeclareAttackers)
        .build();
    let old = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let s = attacks(&s, &SZAREKH_THE_SILENT_KING);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    let take = |id| {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![id],
        };
        apply(&s, action, &ApplyFlags::default())
    };
    assert!(take(old).is_err(), "not milled this way");
    assert!(take(s.find_in_graveyard(P0, &SOL_RING).unwrap()).is_err());
    assert!(take(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap()).is_err());
    let milled = *s
        .player(P0)
        .graveyard
        .iter()
        .find(|id| **id != old && s.object(**id).unwrap().card.name == "Ornithopter")
        .unwrap();
    assert!(
        take(milled)
            .unwrap()
            .find_in_hand(P0, &ORNITHOPTER)
            .is_some()
    );
    let none = choose(&s, P0, vec![]);
    assert!(none.player(P0).hand.is_empty());
}

/// Tallyman of Nurgle: nothing, one card for 1 life, or seven for 7.
#[test]
fn tallyman_of_nurgle_draws_for_the_dead() {
    for (died, n) in [(0, 0), (1, 1), (6, 1), (7, 7), (9, 7)] {
        let s = Scenario::new()
            .battlefield(P0, &[TALLYMAN_OF_NURGLE])
            .unknown_library(P0, 10)
            .creatures_died_this_turn(died)
            .build();
        let s = through_end_step(&s);
        assert_eq!(s.player(P0).hand.len(), n, "{died} died");
        assert_eq!(s.player(P0).life, 20 - n as i32);
    }
}

/// Technomancer: any number of artifact creature cards with total mana value
/// 6 or less, those milled and those there before (ruling), or none.
#[test]
fn technomancer_returns_artifact_creatures() {
    let s = Scenario::new()
        .hand(P0, &[TECHNOMANCER])
        .library(P0, &[ORNITHOPTER, SOL_RING, FOREST, FOREST])
        .graveyard(P0, &[CRYPTEK, CHRONOMANCER, FLAYED_ONE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = cast_it(&s, P0, &TECHNOMANCER, vec![]);
    let id = |card: &OracleId| s.find_in_graveyard(P0, card).unwrap();
    let take = |cards: &[&OracleId]| {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: cards.iter().map(|c| id(c)).collect(),
        };
        apply(&s, action, &ApplyFlags::default())
    };
    assert!(take(&[&GRIZZLY_BEARS]).is_err());
    assert!(take(&[&SOL_RING]).is_err());
    assert!(take(&[&CRYPTEK, &FLAYED_ONE]).is_err(), "4 + 3");
    let t = take(&[&CRYPTEK, &CHRONOMANCER, &ORNITHOPTER]).unwrap();
    for card in [&CRYPTEK, &CHRONOMANCER, &ORNITHOPTER] {
        bf(&t, P0, card);
    }
    assert!(take(&[]).is_ok());
}

/// The War in Heaven: draw three and lose 3 life; mill three; return up to
/// three creature cards with total mana value 8 or less, each an artifact
/// with a necrodermis counter.
#[test]
fn the_war_in_heaven_tells_its_story() {
    let s = Scenario::new()
        .hand(P0, &[THE_WAR_IN_HEAVEN])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = cast_it(&s, P0, &THE_WAR_IN_HEAVEN, vec![]);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 17);
    let next_main = |s: &GameState, turn: u32| {
        advance_until(s, |s| {
            s.turn.number >= turn
                && s.turn.active_player == P0
                && s.turn.step == Step::PrecombatMain
        })
    };
    let s = settle(&next_main(&s, 2));
    assert_eq!(s.player(P0).graveyard.len(), 6);
    let s = next_main(&s, 4);
    let card = |c: &OracleId| Target::Object(s.find_in_graveyard(P0, c).unwrap());
    let too_much = GameAction::ChooseTargets {
        player: P0,
        targets: vec![card(&HILL_GIANT), card(&SERRA_ANGEL)],
    };
    assert!(
        apply(&s, too_much, &ApplyFlags::default()).is_err(),
        "4 + 5"
    );
    let targets = vec![card(&GRIZZLY_BEARS), card(&HILL_GIANT)];
    let s = settle(&choose_targets(&s, P0, targets));
    for c in [&GRIZZLY_BEARS, &HILL_GIANT] {
        let id = bf(&s, P0, c);
        assert!(is_artifact(&s, id));
        assert_eq!(
            s.object(id)
                .unwrap()
                .counter(&CounterKind::Named("necrodermis".into())),
            1
        );
        assert_eq!(s.player(P0).graveyard.len(), 5);
    }
    assert!(s.find_on_battlefield(P0, &THE_WAR_IN_HEAVEN).is_none());
}

/// Their Name Is Death: every nonartifact creature is destroyed.
#[test]
fn their_name_is_death_spares_artifact_creatures() {
    let s = Scenario::new()
        .hand(P0, &[THEIR_NAME_IS_DEATH])
        .battlefield(P0, &[ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = cast_it(&s, P0, &THEIR_NAME_IS_DEATH, vec![]);
    assert_eq!(s.permanents().count(), 2);
    bf(&s, P0, &ORNITHOPTER);
    bf(&s, P1, &ORNITHOPTER);
}

/// Their Number Is Legion: X tapped Necron Warriors, then 1 life for each
/// artifact you control; exiled. (Cast from the graveyard: `poxwalkers_...`.)
#[test]
fn their_number_is_legion_makes_x_warriors() {
    let s = Scenario::new()
        .hand(P0, &[THEIR_NUMBER_IS_LEGION])
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &THEIR_NUMBER_IS_LEGION,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let warriors = named(&s, P0, "Necron Warrior Token");
    assert_eq!(warriors.len(), 2);
    assert!(warriors.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(s.player(P0).life, 23);
    exiled(&s, &THEIR_NUMBER_IS_LEGION);
}

/// Tomb Blade: the damaged player loses 1 life for each creature they control
/// or sacrifices one.
#[test]
fn tomb_blade_costs_life_or_a_creature() {
    let s = attacking(&[TOMB_BLADE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let blade = bf(&s, P0, &TOMB_BLADE);
    let s = attack(&s, P0, &[blade], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 15);
    let kept = choose(&s, P1, vec![]);
    assert_eq!(kept.player(P1).life, 13);
    assert_eq!(kept.permanents().count(), 4);
    let gave = choose(&s, P1, vec![bf(&s, P1, &HILL_GIANT)]);
    assert_eq!(gave.player(P1).life, 15);
    assert_eq!(gave.permanents().count(), 3);
}

/// Trazyn the Infinite: the activated abilities of artifact cards in your
/// graveyard, as its own (ruling); not triggered abilities or keywords
/// (ruling), nor another player's or a nonartifact card's.
#[test]
fn trazyn_has_the_abilities_of_your_dead_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAZYN_THE_INFINITE, ORNITHOPTER])
        .graveyard(P0, &[CHRONOMANCER, SKORPEKH_DESTROYER, ARCO_FLAGELLANT])
        .graveyard(P1, &[SOL_RING])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let trazyn = bf(&s, P0, &TRAZYN_THE_INFINITE);
    assert!(!s.has_keyword(trazyn, Keyword::Flying));
    let texts: Vec<_> = s
        .abilities_of(trazyn)
        .iter()
        .filter_map(|a| match a {
            Ability::Activated(a) => Some(a.text.clone().unwrap_or_default()),
            Ability::Triggered(_) => panic!("a triggered ability"),
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 1, "{texts:?}");
    let i = ability_index(&s, trazyn, "Draw a card");
    let with = |id| activate(&s, P0, trazyn, i, vec![], sacrificing(id));
    assert!(with(trazyn).is_err(), "another artifact");
    let s = settle(&with(bf(&s, P0, &ORNITHOPTER)).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.object(trazyn).unwrap().tapped);
}

/// Triarch Praetorian: two cards for 2 life when it enters from a graveyard,
/// nothing when cast from the hand.
#[test]
fn triarch_praetorian_draws_from_the_grave() {
    let s = Scenario::new()
        .hand(P0, &[TRIARCH_PRAETORIAN])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast_it(&s, P0, &TRIARCH_PRAETORIAN, vec![]);
    assert!(s.player(P0).hand.is_empty());
    let s = Scenario::new()
        .graveyard(P0, &[TRIARCH_PRAETORIAN])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = unearthed(&s, &TRIARCH_PRAETORIAN);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

/// Triarch Stalker: once an opponent is chosen, creatures attacking them have
/// menace; before that, none do.
#[test]
fn triarch_stalker_marks_the_opponent() {
    let build = |step| {
        Scenario::new()
            .battlefield(P0, &[TRIARCH_STALKER, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .step(step)
            .build()
    };
    let menace = |s: &GameState| {
        let bears = bf(s, P0, &GRIZZLY_BEARS);
        let before = s.has_keyword(bears, Keyword::Menace);
        let s = attack(s, P0, &[bears], P1);
        (before, s.has_keyword(bears, Keyword::Menace))
    };
    let s = to_declare_attackers(&build(Step::PrecombatMain));
    assert_eq!(menace(&s), (false, true));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    // The combat began before anyone was chosen.
    assert_eq!(menace(&build(Step::DeclareAttackers)), (false, false));
}

/// Venomcrawler: a counter for each other creature that dies, anyone's.
#[test]
fn venomcrawler_grows_as_creatures_die() {
    let s = Scenario::new()
        .battlefield(P0, &[VENOMCRAWLER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mut s = s;
    for p in [P0, P1] {
        s = cast_it(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(bf(&s, p, &GRIZZLY_BEARS))],
        );
    }
    let crawler = bf(&s, P0, &VENOMCRAWLER);
    assert_eq!(pt(&s, crawler), (4, 4));
    assert!(s.has_keyword(crawler, Keyword::Lifelink));
}

/// Anrakyr with Biotransference: a creature card is an artifact card, and it's
/// cast as an artifact spell.
#[test]
fn anrakyr_casts_a_biotransferred_creature() {
    let s = attacking(&[ANRAKYR_THE_TRAVELLER, BIOTRANSFERENCE])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = attacks(&s, &ANRAKYR_THE_TRAVELLER);
    let s = settle(&cast_from(&s, P0, bears, vec![], offered()).unwrap());
    bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.player(P0).life, 17, "2 for the bears, 1 for the trigger");
    assert_eq!(named(&s, P0, "Necron Warrior Token").len(), 1);
}

/// Anrakyr the Traveller: only as much life as you have can be paid (rule
/// 119.4); a prototyped spell's mana value is the prototype's; an additional
/// cost is still paid (ruling).
#[test]
fn anrakyr_pays_for_the_spell_as_it_is_cast() {
    let kicker_artifact =
        CardDefinition::artifact(OracleId::new("test-kicker"), "Test Kicker", "{2}")
            .with_ability(Ability::kicker("{1}"));
    let build = |life| {
        let s = attacking(&[ANRAKYR_THE_TRAVELLER])
            .hand(P0, &[PHYREXIAN_FLESHGORGER])
            .card_in_hand(P0, kicker_artifact.clone())
            .life(P0, life)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        attacks(&s, &ANRAKYR_THE_TRAVELLER)
    };
    let s = build(20);
    let gorger = s.find_in_hand(P0, &PHYREXIAN_FLESHGORGER).unwrap();
    let kicker = s.find_in_hand_named(P0, "Test Kicker").unwrap();

    let t = choose(&s, P0, vec![gorger]);
    let whole = GameAction::cast(P0, gorger).payment(offered());
    let small = settle(&act(&t, whole.clone().prototyped().build()));
    assert_eq!(small.player(P0).life, 17);
    assert_eq!(pt(&small, bf(&small, P0, &PHYREXIAN_FLESHGORGER)), (3, 3));
    let big = settle(&act(&t, whole.build()));
    assert_eq!(big.player(P0).life, 13);

    let t = choose(&s, P0, vec![kicker]);
    let kick = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..offered()
    };
    let t = settle(&cast_from(&t, P0, kicker, vec![], kick).unwrap());
    assert_eq!(t.player(P0).life, 18);
    assert_eq!(t.player(P0).mana_pool.total(), 0);

    let s = build(6);
    let gorger = s.find_in_hand(P0, &PHYREXIAN_FLESHGORGER).unwrap();
    let choice = GameAction::ChooseObjects {
        player: P0,
        objects: vec![gorger],
    };
    if let Ok(t) = apply(&s, choice, &ApplyFlags::default()) {
        assert!(cast_from(&t, P0, gorger, vec![], offered()).is_err());
    }
}

/// Biotransference: a creature enters as an artifact (ruling: "artifacts
/// enter tapped" applies to it); a land that becomes a creature is one too
/// (rule 613.8); an artifact creature card leaves the graveyard for Imotekh,
/// and Trazyn has its abilities.
#[test]
fn biotransference_reaches_what_looks_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[BIOTRANSFERENCE, MUTAVAULT])
        .battlefield(P1, &[ROOT_MAZE])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let vault = bf(&s, P0, &MUTAVAULT);
    assert!(!is_artifact(&s, vault));
    let s = settle(&use_ability(&s, P0, &MUTAVAULT, "becomes a 2/2", vec![]).unwrap());
    assert!(is_artifact(&s, vault));
    let s = cast_it(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);

    // Sloppity Bilepiper is no artifact by itself.
    let s = Scenario::new()
        .battlefield(P0, &[BIOTRANSFERENCE, TRAZYN_THE_INFINITE])
        .graveyard(P0, &[SLOPPITY_BILEPIPER])
        .build();
    let trazyn = bf(&s, P0, &TRAZYN_THE_INFINITE);
    assert!(
        s.abilities_of(trazyn)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );

    let s = Scenario::new()
        .battlefield(P0, &[BIOTRANSFERENCE, IMOTEKH_THE_STORMLORD])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            instant(
                "Sweep",
                Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
            ),
        )
        .build();
    let s = cast_named(&s, P0, "Sweep");
    assert_eq!(named(&s, P0, "Necron Warrior Token").len(), 2);
}

/// Cryptek: an opponent's card you control comes back under your control; a
/// creature that dies next turn doesn't come back.
#[test]
fn cryptek_keeps_what_it_borrowed() {
    let build = || {
        let s = Scenario::new()
            .battlefield(P0, &[CRYPTEK])
            .graveyard(P1, &[ORNITHOPTER])
            .hand(P0, &[NURGLES_CONSCRIPTION, SHOCK])
            .battlefield(P0, &[MOUNTAIN])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Black, 7)
            .build();
        let thopter = s.find_in_graveyard(P1, &ORNITHOPTER).unwrap();
        let s = cast_it(&s, P0, &NURGLES_CONSCRIPTION, vec![Target::Object(thopter)]);
        let thopter = Target::Object(bf(&s, P0, &ORNITHOPTER));
        settle(&use_ability(&s, P0, &CRYPTEK, "Choose another", vec![thopter]).unwrap())
    };
    let shock = |s: &GameState| {
        let mountain = bf(s, P0, &MOUNTAIN);
        let thopter = Target::Object(bf(s, P0, &ORNITHOPTER));
        settle(&cast(
            s,
            P0,
            &SHOCK,
            vec![thopter],
            Payment::tap(&[mountain]),
        ))
    };
    let s = shock(&build());
    let back = s.object(bf(&s, P0, &ORNITHOPTER)).unwrap();
    assert!(back.tapped && back.owner == P1);

    let next = advance_until(&build(), |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let next = act(&next, GameAction::pass(P1));
    let s = shock(&next);
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
}

/// Mandate of Abaddon: powers below 0 are compared as they are (rule 107.1b).
#[test]
fn mandate_of_abaddon_compares_negative_powers() {
    let weaken = CardDefinition::enchantment(OracleId::new("test-weak"), "Test Weakness", "{0}")
        .with_ability(Ability::anthem(ObjectFilter::creature(), -2, 0));
    let s = Scenario::new()
        .hand(P0, &[MANDATE_OF_ABADDON])
        .permanent(P0, weaken)
        .battlefield(P0, &[ORNITHOPTER, CHRONOMANCER])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let on = |id| cast_it(&s, P0, &MANDATE_OF_ABADDON, vec![Target::Object(id)]);
    let lowest = on(bf(&s, P0, &ORNITHOPTER));
    assert_eq!(lowest.permanents().count(), 5, "none has less than -2");
    let next = on(bf(&s, P0, &CHRONOMANCER));
    assert!(next.find_on_battlefield(P0, &ORNITHOPTER).is_none());
    assert!(next.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert_eq!(next.permanents().count(), 3);
}

/// Nurgle's Rot: destroyed together with the creature, it still comes back.
#[test]
fn nurgles_rot_leaves_with_its_creature() {
    let s = Scenario::new()
        .hand(P0, &[NURGLES_ROT])
        .card_in_hand(
            P0,
            instant(
                "Wipe",
                Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
            ),
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let theirs = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = cast_it(&s, P0, &NURGLES_ROT, vec![theirs]);
    let s = cast_named(&s, P0, "Wipe");
    assert!(s.find_in_hand(P0, &NURGLES_ROT).is_some());
    assert_eq!(named(&s, P0, "Plaguebearer of Nurgle").len(), 1);
}

/// Out of the Tombs: a creature card that can't enter the battlefield is as
/// good as none ("if you can't"); destroyed in response to its upkeep
/// trigger, it mills for the counters it had (rule 608.2h).
#[test]
fn out_of_the_tombs_when_it_cant() {
    let s = Scenario::new()
        .battlefield(P0, &[OUT_OF_THE_TOMBS, GRAFDIGGERS_CAGE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, instant("Study", Effect::draw(1)))
        .build();
    let mut s = cast_named(&s, P0, "Study");
    if let Some(bears) = s.find_in_graveyard(P0, &GRIZZLY_BEARS)
        && s.pending.is_some()
    {
        s = choose(&s, P0, vec![bears]);
    }
    assert_ne!(s.status, GameStatus::InProgress);

    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[OUT_OF_THE_TOMBS])
            .counters(P0, &OUT_OF_THE_TOMBS, CounterKind::Named("eon".into()), 4)
            .card_in_hand(
                P0,
                instant(
                    "Wipe",
                    Effect::exile(Objects::Matching(ObjectFilter::permanent())),
                ),
            ),
        P0,
    );
    let wipe = s.find_in_hand_named(P0, "Wipe").unwrap();
    let s = settle(&cast_from(&s, P0, wipe, vec![], Payment::from_pool()).unwrap());
    // Four cards and the instant.
    assert_eq!(s.player(P0).graveyard.len(), 5);
}

/// Plague Drone: with Alhammarret's Archive, the player who'd gain life
/// chooses whether it's doubled first or lost at once (ruling).
#[test]
fn plague_drone_meets_alhammarrets_archive() {
    let feast = instant(
        "Feast",
        Effect::GainLife {
            player: PlayerRef::EachOpponent,
            amount: Amount::Fixed(3),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[PLAGUE_DRONE])
        .battlefield(P1, &[ALHAMMARRETS_ARCHIVE])
        .card_in_hand(P0, feast)
        .build();
    let card = s.find_in_hand_named(P0, "Feast").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let resolve = |order: Vec<usize>| {
        let order = ReplacementOrder { choice: 0, order };
        act(&s, GameAction::pass(P1).replacement_order(vec![order]))
    };
    let choices = act(&s, GameAction::pass(P1)).replacement_choices;
    assert_eq!(choices.len(), 1);
    assert_eq!(choices[0].player, P1);
    let mut lives = [resolve(vec![0, 1]), resolve(vec![1, 0])].map(|s| s.player(P1).life);
    lives.sort();
    assert_eq!(lives, [14, 17]);
}

/// Sanguinary Priest: it triggers for creatures that die together with it,
/// with the lifelink it had.
#[test]
fn sanguinary_priest_dies_with_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[SANGUINARY_PRIEST, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            instant(
                "Wipe",
                Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
            ),
        )
        .build();
    let s = cast_named(&s, P0, "Wipe");
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.pending.is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// Shard of the Nightbringer: cast by an opponent and taken over on the
/// stack, it wasn't cast by you ("if you cast it").
#[test]
fn shard_of_the_nightbringer_taken_on_the_stack_wasnt_cast_by_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PERPLEXING_CHIMERA])
        .hand(P1, &[SHARD_OF_THE_NIGHTBRINGER])
        .mana(P1, ManaType::Black, 8)
        .build();
    let s = cast(
        &s,
        P1,
        &SHARD_OF_THE_NIGHTBRINGER,
        vec![],
        Payment::from_pool(),
    );
    let s = settle(&option(&resolve_top(&s), P0, 1));
    bf(&s, P0, &SHARD_OF_THE_NIGHTBRINGER);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).life, 20);
}

/// Shard of the Nightbringer: destroyed in response, it still drains.
#[test]
fn shard_of_the_nightbringer_drains_even_if_destroyed() {
    let s = Scenario::new()
        .hand(P0, &[SHARD_OF_THE_NIGHTBRINGER, MURDER])
        .life(P1, 9)
        .mana(P0, ManaType::Black, 11)
        .build();
    let s = cast_it(&s, P0, &SHARD_OF_THE_NIGHTBRINGER, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let shard = Target::Object(bf(&s, P0, &SHARD_OF_THE_NIGHTBRINGER));
    let s = cast_it(&s, P0, &MURDER, vec![shard]);
    assert!(
        s.find_in_graveyard(P0, &SHARD_OF_THE_NIGHTBRINGER)
            .is_some()
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (25, 4));
}

/// Sloppity Bilepiper: it may sacrifice itself; the effect ends with the
/// turn.
#[test]
fn sloppity_bilepiper_plays_only_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SLOPPITY_BILEPIPER])
        .hand(P0, &[ORNITHOPTER])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let piper = bf(&s, P0, &SLOPPITY_BILEPIPER);
    let i = ability_index(&s, piper, "cascade");
    let s = settle(&activate(&s, P0, piper, i, vec![], sacrificing(piper)).unwrap());
    assert!(s.find_on_battlefield(P0, &SLOPPITY_BILEPIPER).is_none());
    let now = cast(&s, P0, &ORNITHOPTER, vec![], Payment::default());
    assert_eq!(now.stack.len(), 2);
    let s = advance_until(&s, |s| {
        s.turn.number > 1 && s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let later = cast(&s, P0, &ORNITHOPTER, vec![], Payment::default());
    assert_eq!(later.stack.len(), 1);
}

/// Szarekh, the Silent King: a Vehicle card counts, and so does a card that
/// was exiled as it was milled (rule 701.17c).
#[test]
fn szarekh_takes_a_vehicle_wherever_it_went() {
    for more in [vec![], vec![REST_IN_PEACE]] {
        let s = Scenario::new()
            .battlefield(P0, &[SZAREKH_THE_SILENT_KING])
            .battlefield(P1, &more)
            .library(P0, &[SMUGGLERS_COPTER, SOL_RING, FOREST, FOREST])
            .step(Step::DeclareAttackers)
            .build();
        let s = attacks(&s, &SZAREKH_THE_SILENT_KING);
        let copter = s
            .find_in_graveyard(P0, &SMUGGLERS_COPTER)
            .unwrap_or_else(|| exiled(&s, &SMUGGLERS_COPTER));
        let s = choose(&s, P0, vec![copter]);
        assert!(s.find_in_hand(P0, &SMUGGLERS_COPTER).is_some());
    }
}

/// Tomb Blade: a player with no creatures loses nothing and isn't asked.
#[test]
fn tomb_blade_finds_no_creatures() {
    let s = attacking(&[TOMB_BLADE])
        .battlefield(P1, &[SOL_RING])
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &TOMB_BLADE)], P1);
    let s = settle(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 15);
}

/// Trazyn the Infinite: mana abilities are activated abilities, so it taps for
/// the mana of a Sol Ring in your graveyard.
#[test]
fn trazyn_taps_for_a_dead_sol_rings_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAZYN_THE_INFINITE])
        .graveyard(P0, &[SOL_RING])
        .build();
    let trazyn = bf(&s, P0, &TRAZYN_THE_INFINITE);
    let i = s
        .abilities_of(trazyn)
        .iter()
        .position(Ability::is_mana_ability)
        .unwrap();
    let s = activate(&s, P0, trazyn, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// Triarch Stalker: a creature attacking the chosen player's planeswalker
/// isn't attacking that player (rule 508.1b).
#[test]
fn triarch_stalker_ignores_attacks_on_planeswalkers() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{3}",
        "Jace",
        4,
    );
    let s = Scenario::new()
        .battlefield(P0, &[TRIARCH_STALKER, GRIZZLY_BEARS])
        .permanent(P1, walker)
        .unknown_library(P0, 3)
        .build();
    let s = to_declare_attackers(&s);
    let walker = s.find_on_battlefield_named(P1, "Test Walker").unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let stalker = bf(&s, P0, &TRIARCH_STALKER);
    let attackers = vec![
        AttackDeclaration {
            attacker: bears,
            target: AttackTarget::Planeswalker(walker),
        },
        AttackDeclaration {
            attacker: stalker,
            target: AttackTarget::Player(P1),
        },
    ];
    let s = act(&s, GameAction::declare_attackers(P0, attackers).build());
    assert!(!s.has_keyword(bears, Keyword::Menace));
    assert!(s.has_keyword(stalker, Keyword::Menace));
}

/// Unearth on the 40K Necrons: one that would die after it was unearthed is
/// exiled instead (ruling); only as a sorcery.
#[test]
fn unearthed_necrons_are_exiled_instead_of_dying() {
    for (card, mana) in [
        (CHRONOMANCER, 3),
        (HEXMARK_DESTROYER, 6),
        (ROYAL_WARDEN, 4),
        (SKORPEKH_LORD, 3),
        (TOMB_BLADE, 8),
        (TRIARCH_PRAETORIAN, 5),
    ] {
        let s = Scenario::new()
            .graveyard(P0, std::slice::from_ref(&card))
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Black, mana)
            .card_in_hand(
                P0,
                instant(
                    "Wipe",
                    Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
                ),
            )
            .build();
        let upkeep = Scenario::new()
            .graveyard(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Black, mana)
            .step(Step::Upkeep)
            .build();
        let early = upkeep.find_in_graveyard(P0, &card).unwrap();
        let i = ability_index(&upkeep, early, "Unearth");
        assert!(activate(&upkeep, P0, early, i, vec![], Payment::from_pool()).is_err());
        let s = unearthed(&s, &card);
        assert_eq!(s.player(P0).mana_pool.total(), 0, "{card}");
        assert!(s.has_keyword(bf(&s, P0, &card), Keyword::Haste));
        let s = cast_named(&s, P0, "Wipe");
        exiled(&s, &card);
    }
}
