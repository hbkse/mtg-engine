//! Colors (rule 105): multicolored (105.2b) and color pairs (105.5):
//! Niv-Mizzet, Guildpact.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn x_counts_the_different_color_pairs_among_your_permanents() {
    // Rule 105.5: Rufus Shinra is white-black, Dire Undercurrents
    // blue-black: two pairs; the monocolored Bear Cub doesn't count.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                NIV_MIZZET_GUILDPACT,
                RUFUS_SHINRA,
                DIRE_UNDERCURRENTS,
                BEAR_CUB,
            ],
        )
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let niv = s.find_on_battlefield(P0, &NIV_MIZZET_GUILDPACT).unwrap();
    let s = attack(&s, P0, &[niv], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Player(P1), Target::Player(P0)]);

    let s = resolve_top(&s);

    assert_eq!(s.player(P1).life, 20 - 6 - 2);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn hexproof_from_multicolored_stops_only_multicolored_sources() {
    // Rule 105.2b: two or more colors is multicolored.
    let s = Scenario::new()
        .battlefield(P0, &[NIV_MIZZET_GUILDPACT])
        .battlefield(P1, &[RUFUS_SHINRA, BEAR_CUB])
        .build();
    let niv = s.find_on_battlefield(P0, &NIV_MIZZET_GUILDPACT).unwrap();
    let rufus = s.find_on_battlefield(P1, &RUFUS_SHINRA).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();

    let spec = TargetSpec::creature();
    assert!(
        !s.legal_targets(&spec, P1, Some(rufus))
            .contains(&Target::Object(niv))
    );
    assert!(
        s.legal_targets(&spec, P1, Some(bear))
            .contains(&Target::Object(niv))
    );
}

#[test]
fn rule_107_4e_chroma_counts_hybrid_symbols_among_permanents_you_control() {
    // Chroma (ability word, 207.2c): the green symbols among the mana
    // costs of permanents you control. Primalcrux has six; Kitchen Finks'
    // two {G/W} hybrid symbols are green too (107.4e). The opponent's
    // permanents and the cards in your graveyard don't count.
    let s = Scenario::new()
        .battlefield(P0, &[PRIMALCRUX, KITCHEN_FINKS, FOREST])
        .battlefield(P1, &[KITCHEN_FINKS])
        .graveyard(P0, &[PRIMALCRUX])
        .build();
    let crux = s.find_on_battlefield(P0, &PRIMALCRUX).unwrap();
    assert_eq!(s.power(crux), Some(8));
    assert_eq!(s.toughness(crux), Some(8));
}

#[test]
fn rule_105_3_the_chosen_color_in_addition_to_other_colors_everywhere() {
    // Rules 105.3 / 613.1e: Painter's Servant makes every card outside the
    // battlefield, spell and permanent the chosen color in addition to its
    // other colors.
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[PAINTERS_SERVANT, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P1, &[PRIMALCRUX])
        .library(P1, &[FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PAINTERS_SERVANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1); // blue
    let servant = s.find_on_battlefield(P0, &PAINTERS_SERVANT).unwrap();
    let colors = |id| s.characteristics_arc(id).unwrap().colors.clone();
    assert_eq!(colors(servant), vec![Color::Blue]);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(colors(bear), vec![Color::Green, Color::Blue]);
    let in_hand = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert_eq!(colors(in_hand), vec![Color::Green, Color::Blue]);
    let crux = s.find_in_graveyard(P1, &PRIMALCRUX).unwrap();
    assert_eq!(colors(crux), vec![Color::Green, Color::Blue]);
    let forest = s.player(P1).library[0];
    assert_eq!(colors(forest), vec![Color::Blue]);
    // A spell on the stack is that color too.
    let s = cast(
        &Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s),
        P0,
        &BEAR_CUB,
        vec![],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    assert_eq!(
        s.characteristics_arc(spell).unwrap().colors,
        vec![Color::Green, Color::Blue]
    );
}

#[test]
fn rule_107_4_chroma_counts_cards_in_a_graveyard() {
    // Umbra Stalker: the black symbols among the cards in your graveyard;
    // the cards in other zones don't count.
    let s = Scenario::new()
        .battlefield(P0, &[UMBRA_STALKER])
        .graveyard(P0, &[UMBRA_STALKER, KITCHEN_FINKS])
        .graveyard(P1, &[UMBRA_STALKER])
        .build();
    let stalker = s.find_on_battlefield(P0, &UMBRA_STALKER).unwrap();
    assert_eq!(s.power(stalker), Some(3));
}

/// Rules 604.3 / 105.2c: "Ghostfire is colorless": a characteristic-
/// defining ability with no keyword, so the card is colorless in the hand
/// and as a spell on the stack, though its mana cost is red.
#[test]
fn rule_604_3_a_colorless_characteristic_defining_ability() {
    let fire = CardDefinition::instant(
        OracleId::new("test-ghost-fire"),
        "Test Ghost Fire",
        "{2}{R}",
    )
    .colorless()
    .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0));
    let s = Scenario::new()
        .card_in_hand(P0, fire)
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Ghost Fire").unwrap();
    assert!(s.characteristics_arc(card).unwrap().colors.is_empty());
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let spell = s.stack[0].source_object();
    assert!(s.characteristics_arc(spell).unwrap().colors.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}
