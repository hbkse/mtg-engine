//! Behaviour tests for the multicolored Commander Masters (CMM) cards,
//! each checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Anikthea: "Whenever Anikthea enters or attacks, exile up to one target
/// non-Aura enchantment card from your graveyard. Create a token that's a
/// copy of that card, except it's a 3/3 black Zombie creature in addition
/// to its other types"; "Other enchantment creatures you control have
/// menace."
#[test]
fn anikthea_raises_an_enchantment_as_a_zombie() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ANIKTHEA_HAND_OF_EREBOS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[HOWLPACK_RESURGENCE, PACIFISM, CRAW_WURM])
        .build();
    let s = play(&s, P0, &ANIKTHEA_HAND_OF_EREBOS, vec![]);
    for card in [PACIFISM, CRAW_WURM] {
        let targets = vec![obj(s.find_in_graveyard(P0, &card).unwrap())];
        let choice = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        assert!(apply(&s, choice, &ApplyFlags::NONE).is_err());
    }
    let anikthea = bf(&s, P0, &ANIKTHEA_HAND_OF_EREBOS);
    assert!(s.has_keyword(anikthea, Keyword::Menace));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Menace));
    let it = s.find_in_graveyard(P0, &HOWLPACK_RESURGENCE).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(it)]));
    exiled(&s, &HOWLPACK_RESURGENCE);
    let token = s
        .find_on_battlefield_named(P0, "Howlpack Resurgence")
        .unwrap();
    assert_eq!(pt(&s, token), (3, 3));
    let c = s.characteristics(token).unwrap();
    assert!(c.types.contains(&CardType::Enchantment) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Zombie"));
    assert_eq!(c.colors, vec![Color::Black]);
    assert!(s.has_keyword(token, Keyword::Menace));
}

/// Anikthea attacking, with no target chosen ("up to one"): no token.
#[test]
fn anikthea_attacking_may_choose_nothing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANIKTHEA_HAND_OF_EREBOS])
        .graveyard(P0, &[HOWLPACK_RESURGENCE])
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &ANIKTHEA_HAND_OF_EREBOS)], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    assert!(s.exile.is_empty());
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counters[&CounterKind::Loyalty]
}

/// Commodore Guff: a loyalty counter on another target planeswalker you
/// control at your end step.
#[test]
fn commodore_guff_helps_another_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[COMMODORE_GUFF, JACE_BELEREN])
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    for refused in [bf(&s, P0, &COMMODORE_GUFF), bf(&s, P1, &JACE_BELEREN)] {
        let choice = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(refused)],
        };
        assert!(apply(&s, choice, &ApplyFlags::NONE).is_err());
    }
    let jace = bf(&s, P0, &JACE_BELEREN);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(jace)]));
    assert_eq!(loyalty(&s, jace), 4);
}

/// Commodore Guff, +1: a 1/1 red Wizard with "{T}: Add {R}. Spend this mana
/// only to cast a planeswalker spell."
#[test]
fn commodore_guff_makes_wizards_that_cast_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[COMMODORE_GUFF])
        .hand(P0, &[JACE_BELEREN, SHOCK])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &COMMODORE_GUFF, "+1", vec![]).unwrap());
    let wizard = s.find_on_battlefield_named(P0, "Wizard Token").unwrap();
    assert_eq!(pt(&s, wizard), (1, 1));
    assert_eq!(s.characteristics(wizard).unwrap().colors, vec![Color::Red]);
    // Summoning sick until its controller's next turn.
    assert!(activate(&s, P0, wizard, 0, vec![], Payment::default()).is_err());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = activate(&s, P0, wizard, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    let shock = try_cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(shock.is_err());
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    let s = play(&s, P0, &JACE_BELEREN, vec![]);
    bf(&s, P0, &JACE_BELEREN);
}

/// Commodore Guff, −3: draw X, X damage to each opponent, X the number of
/// planeswalkers you control as it resolves.
#[test]
fn commodore_guff_draws_and_burns_for_each_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[COMMODORE_GUFF, JACE_BELEREN])
        .battlefield(P1, &[JACE_BELEREN])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &COMMODORE_GUFF, "−3", vec![]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
}

/// Rukarumel: "Slivers you control and nontoken creatures you control are
/// the chosen type in addition to their other creature types. The same is
/// true for creature spells you control and creature cards you own that
/// aren't on the battlefield"; "{3}, {T}: Create a 1/1 colorless Sliver
/// creature token."
#[test]
fn rukarumel_gives_the_chosen_type() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .permanent(
            P0,
            CardDefinition::creature_token("Rat", &[], &["Rat"], 1, 1),
        )
        .battlefield(P1, &[GRIZZLY_BEARS, METALLIC_SLIVER])
        .hand(P0, &[RUKARUMEL_BIOLOGIST, CRAW_WURM, SHOCK])
        .hand(P1, &[CRAW_WURM])
        .library(P0, &[CRAW_WURM])
        .graveyard(P0, &[CRAW_WURM])
        .exile(P0, &[CRAW_WURM])
        .build();
    let s = name(&play(&s, P0, &RUKARUMEL_BIOLOGIST, vec![]), P0, "Elf");
    let elf = |s: &GameState, id: ObjectId| s.characteristics(id).unwrap().has_subtype("Elf");
    let rukarumel = bf(&s, P0, &RUKARUMEL_BIOLOGIST);
    assert!(elf(&s, rukarumel));
    assert!(s.characteristics(rukarumel).unwrap().has_subtype("Human"));
    assert!(elf(&s, bf(&s, P0, &GRIZZLY_BEARS)));
    assert!(!elf(
        &s,
        s.find_on_battlefield_named(P0, "Rat Token").unwrap()
    ));
    assert!(!elf(&s, bf(&s, P0, &FOREST)));
    assert!(!elf(&s, bf(&s, P1, &GRIZZLY_BEARS)));
    assert!(!elf(&s, bf(&s, P1, &METALLIC_SLIVER)));
    assert!(elf(&s, s.find_in_hand(P0, &CRAW_WURM).unwrap()));
    assert!(!elf(&s, s.find_in_hand(P1, &CRAW_WURM).unwrap()));
    assert!(elf(&s, s.player(P0).library[0]));
    assert!(elf(&s, s.find_in_graveyard(P0, &CRAW_WURM).unwrap()));
    assert!(elf(&s, exiled(&s, &CRAW_WURM)));
    let s = cast(&s, P0, &CRAW_WURM, vec![], Payment::from_pool());
    assert!(elf(&s, spell_at(&s, 0)));
    // A Sliver token is one too (untapped next turn).
    let s = resolve_top(&s);
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .add_to(&s);
    let i = ability_index(&s, rukarumel, "Create a 1/1");
    assert!(activate(&s, P0, rukarumel, i, vec![], Payment::from_pool()).is_err());
}

/// Rukarumel's token is a Sliver, so it's the chosen type as well.
#[test]
fn rukarumel_makes_slivers_of_the_chosen_type() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RUKARUMEL_BIOLOGIST])
        .battlefield(P0, &[FERVOR])
        .build();
    let s = name(&play(&s, P0, &RUKARUMEL_BIOLOGIST, vec![]), P0, "Elf");
    let s =
        resolve_top(&use_ability(&s, P0, &RUKARUMEL_BIOLOGIST, "Create a 1/1", vec![]).unwrap());
    let sliver = s.find_on_battlefield_named(P0, "Sliver Token").unwrap();
    let c = s.characteristics(sliver).unwrap();
    assert!(c.has_subtype("Elf") && c.has_subtype("Sliver"));
    assert!(c.colors.is_empty());
}

/// Sliver Gravemother: two of the same legendary Sliver stay; Sliver
/// creature cards in your graveyard have encore for their mana value, others
/// don't.
#[test]
fn sliver_gravemother_stops_the_legend_rule_and_gives_encore() {
    let s = Scenario::new()
        .battlefield(P0, &[SLIVER_GRAVEMOTHER, SLIVER_GRAVEMOTHER])
        .graveyard(P0, &[TAUNTING_SLIVER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let encore = |s: &GameState| {
        activate_from_graveyard(s, P0, &TAUNTING_SLIVER, "Encore", Payment::from_pool())
    };
    let after = encore(&s);
    assert_eq!(after.player(P0).mana_pool.total(), 0, "{{4}}");
    assert_eq!(
        after.find_all_on_battlefield(P0, &SLIVER_GRAVEMOTHER).len(),
        2
    );
    let token = bf(&after, P0, &TAUNTING_SLIVER);
    assert!(after.object(token).unwrap().card.is_token);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let abilities = &s.characteristics(bears).unwrap().abilities;
    assert!(abilities.is_empty(), "not a Sliver");
}

/// Its own encore works from the graveyard for {5}.
#[test]
fn sliver_gravemother_has_encore() {
    let s = Scenario::new()
        .graveyard(P0, &[SLIVER_GRAVEMOTHER])
        .mana(P0, ManaType::Green, 5)
        .build();
    let pay = Payment::from_pool();
    let s = activate_from_graveyard(&s, P0, &SLIVER_GRAVEMOTHER, "Encore", pay);
    assert_eq!(pt(&s, bf(&s, P0, &SLIVER_GRAVEMOTHER)), (6, 6));
    assert!(s.find_in_graveyard(P0, &SLIVER_GRAVEMOTHER).is_none());
}

/// Leori: "Whenever Leori deals combat damage to a player, choose a
/// planeswalker type. Until end of turn, whenever you activate an ability of
/// a planeswalker of that type, copy that ability."
#[test]
fn leori_copies_the_abilities_of_the_planeswalker_type_chosen() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[LEORI_SPARKTOUCHED_HUNTER, JACE_BELEREN, AJANI_GOLDMANE],
        )
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let leori = bf(&s, P0, &LEORI_SPARKTOUCHED_HUNTER);
    let s = resolve_top(&hit_unblocked(&s, leori));
    assert_prompt_from_catalog("Leori's planeswalker type", &s);
    let s = name(&s, P0, "Jace");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    let use_first = |s: &GameState, walker: &OracleId| {
        let id = bf(s, P0, walker);
        resolve_stack(&activate(s, P0, id, 0, vec![], Payment::default()).unwrap())
    };
    // Jace's +2: "Each player draws a card." Ajani's +1: "You gain 2 life."
    let jace = use_first(&s, &JACE_BELEREN);
    let drawn = |s: &GameState| [P0, P1].map(|p| s.player(p).hand.len());
    assert_eq!(drawn(&jace), [2, 2]);
    assert_eq!(loyalty(&jace, bf(&jace, P0, &JACE_BELEREN)), 5);
    assert_eq!(use_first(&s, &AJANI_GOLDMANE).player(P0).life, 22);
}

/// Narci: "Whenever the final chapter ability of a Saga you control
/// resolves, each opponent loses X life and you gain X life, where X is
/// that Saga's mana value", and a card for each enchantment sacrificed,
/// the finished Saga among them (714.4).
#[test]
fn narci_sings_the_final_chapter() {
    let at = |lore| {
        let s = Scenario::new()
            .turn(3)
            .step(Step::Draw)
            .battlefield(P0, &[NARCI_FABLE_SINGER, HISTORY_OF_BENALIA])
            // Past the one it enters with.
            .counters(P0, &HISTORY_OF_BENALIA, CounterKind::lore(), lore)
            .unknown_library(P0, 5)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
        let hand = s.player(P0).hand.len();
        let s = resolve_stack(&s);
        (
            s.player(P0).life,
            s.player(P1).life,
            s.player(P0).hand.len() - hand,
        )
    };
    assert_eq!(at(0), (20, 20, 0), "the second chapter");
    assert_eq!(at(1), (23, 17, 1));
}
