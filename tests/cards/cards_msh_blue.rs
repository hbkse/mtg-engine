//! Behaviour tests for the blue Marvel Super Heroes (MSH) cards: each test
//! puts the card in a position and checks it does what its oracle text
//! says, on both faces of a double-faced card.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::effect::{Effect, Objects};
use mtg_engine::*;

/// The index of the front face's "Transform [this]" ability.
fn transform_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(
            |a| matches!(a, Ability::Activated(x) if x.effect == Effect::Transform(Objects::This)),
        )
        .expect("a transform ability")
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn bruce_banner_draws_x_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUCE_BANNER_THE_INCREDIBLE_HULK])
        .mana(P0, ManaType::Colorless, 4)
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let bruce = s
        .find_on_battlefield(P0, &BRUCE_BANNER_THE_INCREDIBLE_HULK)
        .unwrap();
    let s = resolve_top(&activate_x(&s, P0, bruce, 0, vec![], Payment::from_pool(), 2).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.object(bruce).unwrap().tapped);
}

#[test]
fn bruce_banner_transforms_into_the_incredible_hulk() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUCE_BANNER_THE_INCREDIBLE_HULK])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bruce = s
        .find_on_battlefield(P0, &BRUCE_BANNER_THE_INCREDIBLE_HULK)
        .unwrap();
    let i = transform_index(&s, bruce);
    let s = resolve_top(&activate(&s, P0, bruce, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, bruce), "The Incredible Hulk");
    assert_eq!(s.power(bruce), Some(8));
    assert!(s.has_keyword(bruce, Keyword::Reach));
    assert!(
        !s.abilities_of(bruce)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_))),
        "the front face's abilities are gone"
    );
}

#[test]
fn the_incredible_hulk_grows_when_dealt_damage() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[BRUCE_BANNER_THE_INCREDIBLE_HULK])
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let hulk = s
        .find_on_battlefield(P0, &BRUCE_BANNER_THE_INCREDIBLE_HULK)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hulk)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(plus(&s, hulk), 1);
    assert_eq!(s.turn.extra_combat_ids.len(), 0, "not attacking");
}

#[test]
fn the_incredible_hulk_attacking_untaps_and_fights_again() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[BRUCE_BANNER_THE_INCREDIBLE_HULK])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let hulk = s
        .find_on_battlefield(P0, &BRUCE_BANNER_THE_INCREDIBLE_HULK)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[hulk], P1);
    assert!(s.object(hulk).unwrap().tapped);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bear, hulk);
    let s = advance_until(&s, |s| plus(s, hulk) == 1 && s.stack.is_empty());
    assert!(!s.object(hulk).unwrap().tapped, "untapped");
    assert_eq!(s.turn.extra_combat_ids.len(), 1);
}

#[test]
fn tony_stark_finds_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[TONY_STARK_THE_INVINCIBLE_IRON_MAN])
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[FOREST, GOBLIN_FIREBOMB, FOREST, FOREST, ISLAND])
        .build();
    let tony = s
        .find_on_battlefield(P0, &TONY_STARK_THE_INVINCIBLE_IRON_MAN)
        .unwrap();
    let firebomb = s.player(P0).library[1];
    let s = resolve_top(&activate(&s, P0, tony, 0, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![firebomb]);
    let hand = &s.player(P0).hand;
    assert_eq!(hand.len(), 1);
    assert_eq!(
        s.object(hand[0]).unwrap().card.oracle_id,
        Some(GOBLIN_FIREBOMB)
    );
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(
        s.object(library[0]).unwrap().card.oracle_id,
        Some(ISLAND),
        "the rest went to the bottom"
    );
}

/// Shuri, Wakandan Inventor: artifact spells cost {1} less.
#[test]
fn shuri_makes_artifact_spells_cost_one_less() {
    let s = Scenario::new()
        .battlefield(P0, &[SHURI_WAKANDAN_INVENTOR])
        .hand(P0, &[CHROMATIC_SPHERE])
        .build();
    let s = resolve_top(&cast(&s, P0, &CHROMATIC_SPHERE, vec![], Payment::default()));
    assert!(s.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_some());
}

/// Shuri: "Target artifact you control becomes a copy of a second target
/// artifact you control until end of turn, except it isn't legendary."
#[test]
fn shuri_makes_an_artifact_a_nonlegendary_copy_until_end_of_turn() {
    let relic =
        CardDefinition::artifact(OracleId::new("test-relic"), "Test Relic", "{3}").legendary();
    let s = Scenario::new()
        .battlefield(P0, &[SHURI_WAKANDAN_INVENTOR, CHROMATIC_SPHERE])
        .permanent(P0, relic)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let shuri = s.find_on_battlefield(P0, &SHURI_WAKANDAN_INVENTOR).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let relic = s.find_on_battlefield_named(P0, "Test Relic").unwrap();
    let index = ability_index(&s, shuri, "becomes a copy");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            shuri,
            index,
            vec![Target::Object(sphere), Target::Object(relic)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let chars = s.characteristics(sphere).unwrap();
    assert_eq!(chars.name, "Test Relic");
    assert!(!chars.is_legendary(), "except it isn't legendary");
    assert_eq!(s.pending, None, "no legend rule");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.characteristics(sphere).unwrap().name, "Chromatic Sphere");
}

/// Secret Invasion: the target is exiled and the enchanted creature becomes
/// a copy of it, both until the Aura leaves the battlefield; the enchanted
/// creature has ward {2}.
#[test]
fn secret_invasion_copies_the_exiled_creature_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SECRET_INVASION])
        .hand(P1, &[DISENCHANT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SECRET_INVASION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(), "exiled");
    let chars = s.characteristics(bear).unwrap();
    assert_eq!(chars.name, "Serra Angel");
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(
        s.abilities_of(bear)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|x| x.starts_with("Ward")))),
        "ward {{2}}"
    );
    // The Aura leaves: the copy ends and the Angel returns.
    let aura = s.find_on_battlefield(P0, &SECRET_INVASION).unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    assert_eq!(s.characteristics(bear).unwrap().name, "Bear Cub");
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn tony_stark_transforms_into_the_invincible_iron_man() {
    let s = Scenario::new()
        .battlefield(P0, &[TONY_STARK_THE_INVINCIBLE_IRON_MAN])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let tony = s
        .find_on_battlefield(P0, &TONY_STARK_THE_INVINCIBLE_IRON_MAN)
        .unwrap();
    let i = transform_index(&s, tony);
    let s = resolve_top(&activate(&s, P0, tony, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, tony), "The Invincible Iron Man");
    let c = s.characteristics(tony).unwrap();
    assert!(c.has_type(CardType::Artifact));
    assert!(s.has_keyword(tony, Keyword::Flying));
    assert_eq!(s.power(tony), Some(5));
}

/// Iron Man's beginning-of-combat trigger, resolved up to its choice.
fn iron_man_at_combat(hand: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TONY_STARK_THE_INVINCIBLE_IRON_MAN])
        .hand(P0, hand)
        .build();
    let iron_man = s
        .find_on_battlefield(P0, &TONY_STARK_THE_INVINCIBLE_IRON_MAN)
        .unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    (s, iron_man)
}

#[test]
fn the_invincible_iron_man_suits_up_with_an_equipment() {
    let (s, iron_man) = iron_man_at_combat(&[LEYLINE_AXE]);
    let axe = s.find_in_hand(P0, &LEYLINE_AXE).unwrap();
    let s = choose(&s, P0, vec![axe]);
    let axe = s.find_on_battlefield(P0, &LEYLINE_AXE).unwrap();
    assert_eq!(s.object(axe).unwrap().attached_to, Some(iron_man));
    assert_eq!(s.power(iron_man), Some(6));
}

#[test]
fn the_invincible_iron_man_puts_other_artifacts_in_unattached() {
    let (s, _) = iron_man_at_combat(&[GOBLIN_FIREBOMB]);
    let bomb = s.find_in_hand(P0, &GOBLIN_FIREBOMB).unwrap();
    let s = choose(&s, P0, vec![bomb]);
    let bomb = s.find_on_battlefield(P0, &GOBLIN_FIREBOMB).unwrap();
    assert_eq!(s.object(bomb).unwrap().attached_to, None);
}

/// Ironheart has improvise: artifacts pay {1} each of its own cost ...
#[test]
fn ironheart_is_cast_with_improvise() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE])
        .hand(P0, &[IRONHEART_CLEVER_CHAMPION])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let spheres = s.find_all_on_battlefield(P0, &CHROMATIC_SPHERE);
    let s = cast(
        &s,
        P0,
        &IRONHEART_CLEVER_CHAMPION,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Improvise(spheres.clone())],
            ..Payment::from_pool()
        },
    );
    assert!(spheres.iter().all(|id| s.object(*id).unwrap().tapped));
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &IRONHEART_CLEVER_CHAMPION)
            .is_some()
    );
}

/// ... and gives noncreature spells you cast improvise (rule 610.5), not
/// creature spells.
#[test]
fn ironheart_gives_noncreature_spells_improvise() {
    let s = Scenario::new()
        .battlefield(P0, &[IRONHEART_CLEVER_CHAMPION, CHROMATIC_SPHERE])
        .hand(P0, &[CHROMATIC_SPHERE, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let ironheart = s
        .find_on_battlefield(P0, &IRONHEART_CLEVER_CHAMPION)
        .unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    // The Sphere on the battlefield pays {1} of the one in hand.
    let improvise = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Improvise(ids)],
        ..Payment::from_pool()
    };
    let cast_sphere = cast(&s, P0, &CHROMATIC_SPHERE, vec![], improvise(vec![sphere]));
    assert!(cast_sphere.object(sphere).unwrap().tapped);
    assert_eq!(cast_sphere.player(P0).mana_pool.total(), 1);
    let err = try_cast(&s, P0, &BEAR_CUB, vec![], improvise(vec![ironheart])).unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

/// Aerial Doombot: a flying artifact creature whose power-up puts three
/// +1/+1 counters on it.
#[test]
fn aerial_doombot_powers_up() {
    let s = Scenario::new()
        .battlefield(P0, &[AERIAL_DOOMBOT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bot = s.find_on_battlefield(P0, &AERIAL_DOOMBOT).unwrap();
    assert!(s.has_keyword(bot, Keyword::Flying));
    let i = ability_index(&s, bot, "Power-up");
    let s = resolve_top(&activate(&s, P0, bot, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus(&s, bot), 3);
    assert_eq!(s.power(bot), Some(4));
}

/// Bold Biochemist's power-up: a +1/+1 counter and two cards.
#[test]
fn bold_biochemist_powers_up() {
    let s = Scenario::new()
        .battlefield(P0, &[BOLD_BIOCHEMIST])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let chemist = s.find_on_battlefield(P0, &BOLD_BIOCHEMIST).unwrap();
    let i = ability_index(&s, chemist, "Power-up");
    let s = resolve_top(&activate(&s, P0, chemist, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus(&s, chemist), 1);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// A.I.M. Scientists connive as they enter: discarding a nonland card
/// puts a +1/+1 counter on them.
#[test]
fn aim_scientists_connive_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[A_I_M_SCIENTISTS])
        .library(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &A_I_M_SCIENTISTS,
        vec![],
        Payment::from_pool(),
    ));
    // Draw the Lions, then discard the only card in hand.
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    let scientists = s.find_on_battlefield(P0, &A_I_M_SCIENTISTS).unwrap();
    assert_eq!(s.power(scientists), Some(4));
}

/// Basic landcycling {2}: discard them to find a basic land card.
#[test]
fn aim_scientists_basic_landcycling() {
    let s = Scenario::new()
        .hand(P0, &[A_I_M_SCIENTISTS])
        .library(P0, &[SAVANNAH_LIONS, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let scientists = s.find_in_hand(P0, &A_I_M_SCIENTISTS).unwrap();
    let i = s
        .abilities_of(scientists)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = activate(&s, P0, scientists, i, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &A_I_M_SCIENTISTS).is_some());
    let s = resolve_top(&s);
    let island = s.player(P0).library[1];
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Atlantean Cavalry gets a +1/+1 counter when its controller draws their
/// second card of the turn (the first doesn't count).
#[test]
fn atlantean_cavalry_grows_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[ATLANTEAN_CAVALRY, FUTURIST_FORGE])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let cavalry = s.find_on_battlefield(P0, &ATLANTEAN_CAVALRY).unwrap();
    assert!(s.has_keyword(cavalry, Keyword::Vigilance));
    let forge = s.find_on_battlefield(P0, &FUTURIST_FORGE).unwrap();
    let i = ability_index(&s, forge, "Sacrifice");
    let s = resolve_top(&activate(&s, P0, forge, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(plus(&s, cavalry), 1, "only the second draw");
    assert!(s.stack.is_empty());
}

/// Atlantis Attacks without teamwork: one mode, target player creates a
/// 6/5 Leviathan with hexproof.
#[test]
fn atlantis_attacks_gives_a_player_a_leviathan() {
    let s = Scenario::new()
        .hand(P0, &[ATLANTIS_ATTACKS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &ATLANTIS_ATTACKS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    let leviathan = s
        .find_on_battlefield(P1, &cards::token_ids::LEVIATHAN_6_5_BLUE)
        .expect("P1 created the Leviathan");
    assert_eq!(s.power(leviathan), Some(6));
    assert!(s.has_keyword(leviathan, Keyword::Hexproof));
}

/// With teamwork (total power 4), both modes: the Leviathan and one or two
/// nonland permanents returned to their owners' hands.
#[test]
fn atlantis_attacks_chooses_both_with_teamwork() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[ATLANTIS_ATTACKS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand(P0, &ATLANTIS_ATTACKS).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![
                Target::Player(P0),
                Target::Object(cub),
                Target::Object(lions),
            ])
            .payment(Payment {
                additional: vec![AdditionalCost::Teamwork(vec![angel])],
                ..Payment::from_pool()
            })
            .modes(vec![0, 1])
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::LEVIATHAN_6_5_BLUE)
            .is_some()
    );
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
}

/// Attuma: other Merfolk its controller controls get +1/+1; whenever one
/// or more Merfolk they control attack, they draw a card (once).
#[test]
fn attuma_draws_when_merfolk_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ATTUMA_ATLANTEAN_WARLORD, BRINEBORN_CUTTHROAT])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let attuma = s
        .find_on_battlefield(P0, &ATTUMA_ATLANTEAN_WARLORD)
        .unwrap();
    let cutthroat = s.find_on_battlefield(P0, &BRINEBORN_CUTTHROAT).unwrap();
    assert_eq!(s.power(cutthroat), Some(3));
    assert_eq!(s.power(attuma), Some(3), "only other Merfolk");
    let s = attack(&s, P0, &[attuma, cutthroat], P1);
    assert_eq!(s.stack.len(), 1, "one trigger for the attack");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// ... not when only a non-Merfolk attacks.
#[test]
fn attuma_ignores_other_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ATTUMA_ATLANTEAN_WARLORD, BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(cub), Some(2));
    let s = attack(&s, P0, &[cub], P1);
    assert!(s.stack.is_empty());
}

/// P1's Serra Angel attacks; P0 holds priority with Depower and one blue
/// mana.
fn serra_angel_attacks_p0() -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[DEPOWER])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P1, &[angel], P0);
    apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap()
}

/// Depower costs {2} less targeting an attacking creature: -4/-0 and a
/// card.
#[test]
fn depower_is_cheap_against_an_attacker() {
    let s = serra_angel_attacks_p0();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEPOWER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(angel), Some(0));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// ... and full price against a creature that isn't attacking.
#[test]
fn depower_full_price_otherwise() {
    let s = serra_angel_attacks_p0();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEPOWER,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Echo copies a triggered ability its controller controls from a
/// creature source; one from an artifact isn't a legal target.
#[test]
fn echo_copies_an_ability_from_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ECHO_PERCEPTIVE_PRODIGY])
        .hand(P0, &[HELPFUL_HUNTER, FUTURIST_FORGE])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let echo = s.find_on_battlefield(P0, &ECHO_PERCEPTIVE_PRODIGY).unwrap();
    assert!(s.has_keyword(echo, Keyword::Vigilance));
    let i = ability_index(&s, echo, "Copy target");
    // The Forge's enters trigger: an artifact source.
    let forge = resolve_top(&cast(&s, P0, &FUTURIST_FORGE, vec![], Payment::from_pool()));
    let trigger = forge.stack[0].ability_id.unwrap();
    assert!(
        activate(
            &forge,
            P0,
            echo,
            i,
            vec![Target::Object(trigger)],
            Payment::from_pool()
        )
        .is_err()
    );
    // The Hunter's: a creature source.
    let s = resolve_top(&cast(&s, P0, &HELPFUL_HUNTER, vec![], Payment::from_pool()));
    let trigger = s.stack[0].ability_id.unwrap();
    let s = activate(
        &s,
        P0,
        echo,
        i,
        vec![Target::Object(trigger)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 3, "Forge + two draws");
}

/// Falcon creates Redwing as he enters.
#[test]
fn falcon_creates_redwing() {
    let s = Scenario::new()
        .hand(P0, &[FALCON_WINGED_WONDER])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FALCON_WINGED_WONDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let redwing = s
        .find_on_battlefield(P0, &cards::token_ids::REDWING)
        .expect("Redwing");
    assert!(s.has_keyword(redwing, Keyword::Flying));
    let falcon = s.find_on_battlefield(P0, &FALCON_WINGED_WONDER).unwrap();
    assert!(s.has_keyword(falcon, Keyword::Flying));
}

/// Falcon's Wing Harness attaches itself as it enters: +1/+1, flying and
/// ward {1}.
#[test]
fn falcons_wing_harness_attaches_on_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FALCONS_WING_HARNESS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FALCONS_WING_HARNESS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let harness = s.find_on_battlefield(P0, &FALCONS_WING_HARNESS).unwrap();
    assert_eq!(s.object(harness).unwrap().attached_to, Some(cub));
    assert_eq!(s.power(cub), Some(3));
    assert!(s.has_keyword(cub, Keyword::Flying));
    assert!(
        s.abilities_of(cub)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref() == Some("Ward {1}"))),
        "ward {{1}}"
    );
}

/// Frozen in Ice taps the enchanted creature as it enters; the creature
/// loses all abilities and doesn't untap.
#[test]
fn frozen_in_ice_keeps_a_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FROZEN_IN_ICE])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FROZEN_IN_ICE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(angel).unwrap().tapped, "can't become untapped");
}

/// Futurist Forge draws a card as it enters, and two more when sacrificed.
#[test]
fn futurist_forge_draws() {
    let s = Scenario::new()
        .hand(P0, &[FUTURIST_FORGE])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &FUTURIST_FORGE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    let forge = s.find_on_battlefield(P0, &FUTURIST_FORGE).unwrap();
    let i = ability_index(&s, forge, "Sacrifice");
    let s = resolve_top(&activate(&s, P0, forge, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &FUTURIST_FORGE).is_some());
}

/// Giant-Sized Flying Ant (flash, flying) taps or untaps a nonland
/// permanent as it enters.
#[test]
fn giant_sized_flying_ant_taps_or_untaps() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[GIANT_SIZED_FLYING_ANT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_SIZED_FLYING_ANT,
        vec![],
        Payment::from_pool(),
    ));
    let ant = s.find_on_battlefield(P0, &GIANT_SIZED_FLYING_ANT).unwrap();
    assert!(s.has_keyword(ant, Keyword::Flying));
    let tap = resolve_top(&choose_targets(
        &option(&s, P0, 0),
        P0,
        vec![Target::Object(angel)],
    ));
    assert!(tap.object(angel).unwrap().tapped);
    let untap = resolve_top(&choose_targets(
        &option(&s, P0, 1),
        P0,
        vec![Target::Object(cub)],
    ));
    assert!(!untap.object(cub).unwrap().tapped);
}

/// Hydraulic Helper's {U} can pay for an artifact spell, not a
/// nonartifact one.
#[test]
fn hydraulic_helper_mana_only_for_artifact_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[HYDRAULIC_HELPER])
        .hand(P0, &[OPT, FUTURIST_FORGE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let helper = s.find_on_battlefield(P0, &HYDRAULIC_HELPER).unwrap();
    assert!(s.has_keyword(helper, Keyword::Defender));
    let i = s
        .abilities_of(helper)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, helper, i, vec![], Payment::default()).unwrap();
    assert!(s.object(helper).unwrap().tapped);
    assert!(try_cast(&s, P0, &OPT, vec![], Payment::from_pool()).is_err());
    let s = cast(&s, P0, &FUTURIST_FORGE, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// I Am Iron Man: an artifact becomes a 4/4 artifact creature with flying
/// until end of turn, and its caster draws a card.
#[test]
fn i_am_iron_man_animates_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[HEDRON_ARCHIVE])
        .hand(P0, &[I_AM_IRON_MAN])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let archive = s.find_on_battlefield(P0, &HEDRON_ARCHIVE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &I_AM_IRON_MAN,
        vec![Target::Object(archive)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(archive).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert_eq!((s.power(archive), s.toughness(archive)), (Some(4), Some(4)));
    assert!(s.has_keyword(archive, Keyword::Flying));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Iron Lad reveals the top card: an artifact card means a draw; any
/// other card, none.
#[test]
fn iron_lad_draws_an_artifact_on_top() {
    let lad = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[IRON_LAD_DIVERGING_DESTINY])
            .library(P0, &[top])
            .build();
        let lad = s
            .find_on_battlefield(P0, &IRON_LAD_DIVERGING_DESTINY)
            .unwrap();
        assert!(s.has_keyword(lad, Keyword::Flying));
        let i = ability_index(&s, lad, "Reveal");
        resolve_top(&activate(&s, P0, lad, i, vec![], Payment::default()).unwrap())
    };
    let s = lad(HEDRON_ARCHIVE);
    assert!(s.find_in_hand(P0, &HEDRON_ARCHIVE).is_some());
    let s = lad(ISLAND);
    assert!(s.player(P0).hand.is_empty());
}

/// Justice returns up to one nonland, nontoken permanent as he enters.
#[test]
fn justice_bounces_a_permanent_on_entering() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[JUSTICE_VANCE_ASTROVIK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JUSTICE_VANCE_ASTROVIK,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    let justice = s.find_on_battlefield(P0, &JUSTICE_VANCE_ASTROVIK).unwrap();
    assert_eq!(
        plus(&s, justice),
        0,
        "not a permanent Justice's controller controls"
    );
}

/// Whenever another nonland permanent its controller controls returns to
/// its owner's hand, Justice gets a +1/+1 counter.
#[test]
fn justice_grows_when_your_permanent_is_returned() {
    let s = Scenario::new()
        .battlefield(P0, &[JUSTICE_VANCE_ASTROVIK, BEAR_CUB])
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let justice = s.find_on_battlefield(P0, &JUSTICE_VANCE_ASTROVIK).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(plus(&s, justice), 1);
}

/// Leader, Super-Genius: at the beginning of combat on its controller's
/// turn, target creature they control connives (rule 701.50a); a creature
/// they control conniving is replaced by drawing a card first (614.1a).
#[test]
fn leader_super_genius_draws_before_each_connive() {
    let s = Scenario::new()
        .battlefield(P0, &[LEADER_SUPER_GENIUS, BEAR_CUB])
        .library(P0, &[FOREST, SAVANNAH_LIONS, ISLAND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    // Leader's draw, then the connive's draw: two cards, one to discard.
    assert_eq!(s.player(P0).hand.len(), 2);
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.power(bear), Some(3), "a nonland card was discarded");
}

/// Kid Loki gets a +1/+1 counter when its controller draws their second
/// card of the turn.
#[test]
fn kid_loki_grows_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[KID_LOKI, FUTURIST_FORGE])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let loki = s.find_on_battlefield(P0, &KID_LOKI).unwrap();
    let forge = s.find_on_battlefield(P0, &FUTURIST_FORGE).unwrap();
    let i = ability_index(&s, forge, "Sacrifice");
    let s = resolve_top(&activate(&s, P0, forge, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert_eq!(plus(&s, loki), 1);
    assert!(
        s.has_keyword(loki, Keyword::Hexproof),
        "its controller put a +1/+1 counter on it this turn"
    );
}

/// Kid Loki: each creature its controller put a +1/+1 counter on this
/// turn has hexproof; the others don't.
#[test]
fn kid_loki_gives_hexproof_to_creatures_you_put_counters_on() {
    let s = Scenario::new()
        .battlefield(P0, &[KID_LOKI, STATURE_SIZE_SHIFTER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let loki = s.find_on_battlefield(P0, &KID_LOKI).unwrap();
    let stature = s.find_on_battlefield(P0, &STATURE_SIZE_SHIFTER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(stature, Keyword::Hexproof));
    let i = ability_index(&s, stature, "Power-up");
    let s = resolve_top(&activate_x(&s, P0, stature, i, vec![], Payment::from_pool(), 1).unwrap());
    assert_eq!(plus(&s, stature), 1);
    assert!(s.has_keyword(stature, Keyword::Hexproof));
    assert!(!s.has_keyword(bear, Keyword::Hexproof));
    assert!(!s.has_keyword(loki, Keyword::Hexproof));
}

/// Loki, God of Mischief: "Whenever a player or permanent becomes the
/// target of an ability you control, draw a card. This ability triggers
/// only once each turn." A spell's targets don't count.
#[test]
fn loki_god_of_mischief_draws_once_when_your_ability_targets() {
    let wand =
        CardDefinition::artifact(OracleId::new("test-wand"), "Test Wand", "{0}").with_ability(
            Ability::activated(vec![], vec![TargetSpec::any_target()], Effect::damage(1, 0)),
        );
    let s = Scenario::new()
        .battlefield(P0, &[LOKI_GOD_OF_MISCHIEF, MOUNTAIN])
        .permanent(P0, wand)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let wand = s.find_on_battlefield_named(P0, "Test Wand").unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 1, "a spell's target: no trigger");
    let s = resolve_top(&s);
    let s = activate(
        &s,
        P0,
        wand,
        0,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "a player targeted by your ability");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = activate(
        &s,
        P0,
        wand,
        0,
        vec![Target::Object(angel)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "only once each turn");
}

/// Mister Fantastic: whenever one or more tokens its controller controls
/// enter, they may draw a card (once for tokens entering together).
#[test]
fn mister_fantastic_draws_when_tokens_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTER_FANTASTIC_REED_RICHARDS, SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[MULTIVERSAL_INCURSION])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let fantastic = s
        .find_on_battlefield(P0, &MISTER_FANTASTIC_REED_RICHARDS)
        .unwrap();
    assert!(s.has_keyword(fantastic, Keyword::Reach));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MULTIVERSAL_INCURSION,
        vec![],
        Payment::from_pool(),
    ));
    // One trigger for the three tokens entering together, from Mister
    // Fantastic and from his token copy, which sees them enter with it
    // (rule 603.6a).
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// ... and the draw is optional.
#[test]
fn mister_fantastic_may_decline() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTER_FANTASTIC_REED_RICHARDS])
        .hand(P0, &[S_H_I_E_L_D_DEPLOYMENT_DRONE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &S_H_I_E_L_D_DEPLOYMENT_DRONE,
        vec![],
        Payment::from_pool(),
    ));
    // The Drone isn't a token: only its Soldier triggers Mister Fantastic.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::SOLDIER_1_1_WHITE)
            .is_some()
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.player(P0).hand.is_empty());
}

/// Ms. Marvel: a spell targeting a creature its controller controls draws
/// a card and sets her base power to the cards in hand until end of turn.
#[test]
fn ms_marvel_embiggens_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[MS_MARVEL_KAMALA_KHAN])
        .hand(P0, &[GIANT_GROWTH, ISLAND, FOREST])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let marvel = s.find_on_battlefield(P0, &MS_MARVEL_KAMALA_KHAN).unwrap();
    assert!(s.has_keyword(marvel, Keyword::Reach));
    assert!(s.has_keyword(marvel, Keyword::Vigilance));
    assert_eq!(s.max_hand_size(P0), None, "no maximum hand size");
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(marvel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.power(marvel), Some(3), "base power: three cards in hand");
    let s = resolve_top(&s);
    assert_eq!(s.power(marvel), Some(6));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.power(marvel), Some(1), "only until end of turn");
}

/// Multiversal Incursion copies each nontoken creature its caster
/// controls; the copies aren't legendary.
#[test]
fn multiversal_incursion_copies_nontoken_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[KID_LOKI, BEAR_CUB])
        .permanent(
            P0,
            cards::token(&cards::token_ids::SOLDIER_1_1_WHITE).unwrap(),
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MULTIVERSAL_INCURSION])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MULTIVERSAL_INCURSION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.find_all_on_battlefield(P0, &KID_LOKI).len(), 2);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 2);
    assert_eq!(
        s.find_all_on_battlefield(P0, &cards::token_ids::SOLDIER_1_1_WHITE)
            .len(),
        1,
        "tokens aren't copied"
    );
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
}

/// Namor's power is the number of Merfolk its controller controls; a
/// noncreature spell with blue mana symbols makes that many Merfolk.
#[test]
fn namor_makes_merfolk_for_blue_symbols() {
    let s = Scenario::new()
        .battlefield(P0, &[NAMOR_THE_SUB_MARINER])
        .hand(P0, &[CANCEL, OPT])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let namor = s.find_on_battlefield(P0, &NAMOR_THE_SUB_MARINER).unwrap();
    assert!(s.has_keyword(namor, Keyword::Flying));
    assert_eq!(s.power(namor), Some(1), "Namor is a Merfolk");
    assert_eq!(s.toughness(namor), Some(4));
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let merfolk = cards::token_ids::MERFOLK_1_1_BLUE;
    assert_eq!(s.find_all_on_battlefield(P0, &merfolk).len(), 1);
    assert_eq!(s.power(namor), Some(2));
}

/// ... two blue symbols, two Merfolk; a spell with none makes none.
#[test]
fn namor_counts_each_blue_symbol() {
    let s = Scenario::new()
        .battlefield(P0, &[NAMOR_THE_SUB_MARINER])
        .hand(P0, &[CANCEL, GIANT_GROWTH])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let namor = s.find_on_battlefield(P0, &NAMOR_THE_SUB_MARINER).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(namor)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no blue symbol, no trigger");
    let growth = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &CANCEL,
        vec![Target::Object(growth)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let merfolk = cards::token_ids::MERFOLK_1_1_BLUE;
    assert_eq!(s.find_all_on_battlefield(P0, &merfolk).len(), 2);
}

/// Pym Particles: vigilance and unblockable this turn, then a card.
#[test]
fn pym_particles_shrinks_past_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[PYM_PARTICLES])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PYM_PARTICLES,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(s.cant_be_blocked(bear));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(bear, Keyword::Vigilance));
    assert!(!s.cant_be_blocked(bear));
}

/// Rewrite History loots and gets a plan counter when creatures its
/// controller controls become tapped; the fourth plan counter sacrifices
/// it and returns up to two instants and sorceries.
#[test]
fn rewrite_history_plans_and_returns_spells() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[REWRITE_HISTORY, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &REWRITE_HISTORY, CounterKind::Named("plan".into()), 3)
        .graveyard(P0, &[OPT, LIGHTNING_BOLT, GIANT_GROWTH])
        .library(P0, &[ISLAND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[bear, lions], P1);
    assert_eq!(s.stack.len(), 1, "one trigger for both attackers");
    // Draw the Island, then discard it (the only card in hand).
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.stack.len(), 1, "the fourth plan counter");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &REWRITE_HISTORY).is_some());
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(opt), Target::Object(bolt)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
}

/// S.H.I.E.L.D. Deployment Drone, a flying artifact creature, makes a
/// Soldier as it enters.
#[test]
fn shield_deployment_drone_makes_a_soldier() {
    let s = Scenario::new()
        .hand(P0, &[S_H_I_E_L_D_DEPLOYMENT_DRONE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &S_H_I_E_L_D_DEPLOYMENT_DRONE,
        vec![],
        Payment::from_pool(),
    ));
    let drone = s
        .find_on_battlefield(P0, &S_H_I_E_L_D_DEPLOYMENT_DRONE)
        .unwrap();
    assert!(s.has_keyword(drone, Keyword::Flying));
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::SOLDIER_1_1_WHITE)
            .is_some()
    );
}

/// S.H.I.E.L.D. Flying Car (flash) blinks a creature its controller
/// controls until the next end step.
#[test]
fn shield_flying_car_blinks_a_creature_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[S_H_I_E_L_D_FLYING_CAR])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &S_H_I_E_L_D_FLYING_CAR,
        vec![],
        Payment::from_pool(),
    ));
    let car = s.find_on_battlefield(P0, &S_H_I_E_L_D_FLYING_CAR).unwrap();
    assert!(s.has_keyword(car, Keyword::Flying));
    assert!(!s.is_creature(car), "a Vehicle until crewed");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Stature can't be blocked while her power is 1 or less; her power-up
/// puts X +1/+1 counters on her.
#[test]
fn stature_is_unblockable_while_small() {
    let s = Scenario::new()
        .battlefield(P0, &[STATURE_SIZE_SHIFTER])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let stature = s.find_on_battlefield(P0, &STATURE_SIZE_SHIFTER).unwrap();
    assert!(s.cant_be_blocked(stature));
    let i = ability_index(&s, stature, "Power-up");
    let s = resolve_top(&activate_x(&s, P0, stature, i, vec![], Payment::from_pool(), 2).unwrap());
    assert_eq!(plus(&s, stature), 2);
    assert_eq!(s.power(stature), Some(3));
    assert!(!s.cant_be_blocked(stature));
}

/// Super Suit (flash) attaches to a creature as it enters and untaps it;
/// equipped creature gets +1/+2.
#[test]
fn super_suit_attaches_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[SUPER_SUIT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SUPER_SUIT, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(!s.object(bear).unwrap().tapped);
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(4));
}

/// Thirst for Knowledge: draw three, then discard an artifact card ...
#[test]
fn thirst_for_knowledge_discards_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[THIRST_FOR_KNOWLEDGE])
        .library(P0, &[AERIAL_DOOMBOT, ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THIRST_FOR_KNOWLEDGE,
        vec![],
        Payment::from_pool(),
    ));
    let doombot = s.find_in_hand(P0, &AERIAL_DOOMBOT).unwrap();
    let s = choose(&s, P0, vec![doombot]);
    assert!(s.find_in_graveyard(P0, &AERIAL_DOOMBOT).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// ... or two cards.
#[test]
fn thirst_for_knowledge_discards_two_otherwise() {
    let s = Scenario::new()
        .hand(P0, &[THIRST_FOR_KNOWLEDGE])
        .library(P0, &[AERIAL_DOOMBOT, ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THIRST_FOR_KNOWLEDGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![island, forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &AERIAL_DOOMBOT).is_some());
}

/// Trickster's Stratagem: the creature's owner puts it second from the top
/// (or on the bottom), then a creature its caster controls connives.
#[test]
fn tricksters_stratagem_tucks_and_connives() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[TRICKSTERS_STRATAGEM])
        .library(P0, &[SAVANNAH_LIONS])
        .library(P1, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRICKSTERS_STRATAGEM,
        vec![Target::Object(angel), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::TopOrBottom {
                from_top: Some(2),
                ..
            },
            ..
        })
    ));
    let s = option(&s, P1, 0);
    let second = s.player(P1).library[1];
    assert_eq!(s.object(second).unwrap().card.oracle_id, Some(SERRA_ANGEL));
    // The Lions were drawn and discarded: a nonland card.
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.power(bear), Some(3));
}

/// ... the second target is optional; the owner may choose the bottom.
#[test]
fn tricksters_stratagem_without_a_conniver() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[TRICKSTERS_STRATAGEM])
        .library(P1, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRICKSTERS_STRATAGEM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = option(&s, P1, 1);
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.oracle_id, Some(SERRA_ANGEL));
    assert!(s.player(P0).hand.is_empty());
}

/// We Say Thee Nay! counters a spell unless its controller pays {2} ...
#[test]
fn we_say_thee_nay_asks_for_two() {
    let s = Scenario::new()
        .hand(P0, &[OPT, WE_SAY_THEE_NAY])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 3)
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WE_SAY_THEE_NAY,
        vec![Target::Object(opt)],
        Payment::from_pool(),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { mana, .. },
            ..
        }) => assert_eq!(mana.to_string(), "{2}"),
        other => panic!("expected a pay-cost decision, got {other:?}"),
    }
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert!(s.stack.is_empty());
}

/// ... or {4} if it was cast using teamwork.
#[test]
fn we_say_thee_nay_asks_for_four_with_teamwork() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[OPT, WE_SAY_THEE_NAY])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = spell_at(&s, 0);
    let nay = s.find_in_hand(P0, &WE_SAY_THEE_NAY).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, nay)
            .targets(vec![Target::Object(opt)])
            .payment(Payment {
                additional: vec![AdditionalCost::Teamwork(vec![bear])],
                ..Payment::from_pool()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.object(bear).unwrap().tapped);
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { mana, .. },
            ..
        }) => assert_eq!(mana.to_string(), "{4}"),
        other => panic!("expected a pay-cost decision, got {other:?}"),
    }
}

/// Wiccan: whenever its controller casts a noncreature spell, it exiles
/// another nonland, nontoken permanent until the next end step.
#[test]
fn wiccan_blinks_a_permanent_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[WICCAN_RISING_MAGICIAN])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[OPT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let wiccan = s.find_on_battlefield(P0, &WICCAN_RISING_MAGICIAN).unwrap();
    assert!(s.has_keyword(wiccan, Keyword::Flying));
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let s = keep_all(&resolve_top(&s));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "back under its owner's control"
    );
}

/// The Wondrous Wasp taps a creature as it enters; it loses all abilities
/// while the Wasp remains.
#[test]
fn the_wondrous_wasp_stings() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[THE_WONDROUS_WASP, UNSUMMON])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_WONDROUS_WASP,
        vec![],
        Payment::from_pool(),
    ));
    let wasp = s.find_on_battlefield(P0, &THE_WONDROUS_WASP).unwrap();
    assert!(s.has_keyword(wasp, Keyword::Flash));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).unwrap().tapped);
    assert!(!s.has_keyword(angel, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(
        !s.has_keyword(angel, Keyword::Flying),
        "not only until end of turn"
    );
}

/// ... and gets them back once the Wasp leaves.
#[test]
fn the_wondrous_wasp_sting_ends_when_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[THE_WONDROUS_WASP, UNSUMMON])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_WONDROUS_WASP,
        vec![],
        Payment::from_pool(),
    ));
    let wasp = s.find_on_battlefield(P0, &THE_WONDROUS_WASP).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(wasp)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(angel, Keyword::Flying));
}

/// Super Intelligence: the controller of the enchanted creature draws at
/// the beginning of their upkeep (on your own creature: your upkeep).
#[test]
fn super_intelligence_draws_for_the_enchanted_creatures_controller() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::End)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SUPER_INTELLIGENCE, P0, &BEAR_CUB)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    assert_eq!(
        theirs.player(P0).hand.len(),
        0,
        "not in the opponent's upkeep"
    );
    let s = advance_until(&theirs, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "you draw in your upkeep");
}

/// Kang the Conqueror: "Power-up — {5}{U}{U}{U}: Put a +1/+1 counter on
/// Kang. Take an extra turn after this one. During that turn, power-up
/// abilities can't be activated."
#[test]
fn kang_takes_an_extra_turn_without_power_ups() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[KANG_THE_CONQUEROR, BRAVE_BRAWLER])
        .mana(P0, ManaType::Blue, 8)
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .build();
    let kang = s.find_on_battlefield(P0, &KANG_THE_CONQUEROR).unwrap();
    let power_up = ability_index(&s, kang, "Power-up");

    let s = resolve_top(&activate(&s, P0, kang, power_up, vec![], Payment::from_pool()).unwrap());

    assert_eq!(s.power(kang), Some(5));
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.turn.active_player, P0, "the extra turn");
    let brawler = s.find_on_battlefield(P0, &BRAVE_BRAWLER).unwrap();
    let brawler_power_up = ability_index(&s, brawler, "Power-up");
    let s = Scenario::new().mana(P0, ManaType::White, 5).add_to(&s);
    assert!(
        activate(
            &s,
            P0,
            brawler,
            brawler_power_up,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "no power-up abilities during that turn"
    );
}
