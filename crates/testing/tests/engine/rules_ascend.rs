//! Ascend and the city's blessing (rule 702.131): on a permanent, "any
//! time you control ten or more permanents and you don't have the city's
//! blessing, you get the city's blessing for the rest of the game"
//! (702.131b); on an instant or sorcery, the same as the spell resolves
//! (702.131a).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Test Swordtooth" 2/2 with ascend and "as long as you have the city's
/// blessing, this creature gets +1/+0".
fn swordtooth() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-swordtooth"),
        "Test Swordtooth",
        "{0}",
        &["Dinosaur"],
        2,
        2,
    )
    .with_ability(Ability::ascend())
    .with_ability(Ability::as_long_as(
        Condition::citys_blessing(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
}

/// "Test Secrets" {0} sorcery: "Ascend. Draw two cards. If you have the
/// city's blessing, draw three cards instead."
fn secrets() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-secrets"), "Test Secrets", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ascend(),
            Effect::if_else(
                Condition::citys_blessing(),
                Effect::draw(3),
                Effect::draw(2),
            ),
        ]),
    )
}

fn forests(n: usize) -> Vec<OracleId> {
    vec![FOREST; n]
}

/// Rule 702.131b: the tenth permanent gives the blessing at once (a land
/// played: nobody gets priority in between, the ruling), and the bonus
/// applies.
#[test]
fn rule_702_131b_tenth_permanent_gives_the_blessing() {
    let s = Scenario::new()
        .permanent(P0, swordtooth())
        .battlefield(P0, &forests(8))
        .hand(P0, &[FOREST])
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Swordtooth").unwrap();
    assert!(!s.player(P0).citys_blessing);
    assert_eq!(s.power(me), Some(2));
    let s = play_land(&s, P0, &FOREST);
    assert!(s.player(P0).citys_blessing);
    assert_eq!(s.power(me), Some(3));
    assert!(!s.player(P1).citys_blessing);
    // Rule 702.131c: the turn view shows who has it.
    let view = queries::turn_view(&s);
    assert_eq!(view.player_designations.len(), 1);
    assert_eq!(view.player_designations[0].player, P0);
    assert_eq!(view.player_designations[0].label, "City's blessing");
}

/// Rules 702.131b-c (rulings): ten permanents without a permanent with
/// ascend give nothing; the blessing, once had, stays when the permanents
/// are gone.
#[test]
fn rule_702_131c_the_blessing_lasts_the_rest_of_the_game() {
    let s = Scenario::new()
        .battlefield(P0, &forests(9))
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(!s.player(P0).citys_blessing, "no ascend");

    let doom = CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, swordtooth())
        .battlefield(P0, &forests(9))
        .card_in_hand(P0, doom)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Swordtooth").unwrap();
    let card = s.find_in_hand_named(P0, "Test Doom").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Object(me)], Payment::from_pool()).unwrap();
    assert!(s.player(P0).citys_blessing, "ten permanents and ascend");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Test Swordtooth").is_none());
    assert!(s.player(P0).citys_blessing, "kept");
}

/// Rule 702.131b (Wayward Swordtooth's ruling): a tenth permanent that a
/// state-based action removes right away still gives the blessing first.
#[test]
fn rule_702_131b_blessing_comes_before_state_based_actions() {
    let wisp = CardDefinition::creature(
        OracleId::new("test-wisp"),
        "Test Wisp",
        "{0}",
        &["Spirit"],
        0,
        0,
    );
    let s = Scenario::new()
        .permanent(P0, swordtooth())
        .battlefield(P0, &forests(8))
        .card_in_hand(P0, wisp)
        .build();
    let card = s.find_in_hand_named(P0, "Test Wisp").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield_named(P0, "Test Wisp").is_none(),
        "died"
    );
    assert!(s.player(P0).citys_blessing);
}

/// Rule 702.131d: continuous effects are reapplied before trigger
/// conditions are checked: the ascend creature entering as the tenth
/// permanent is already 3/2 for "whenever a creature with power 3 or
/// greater you control enters".
#[test]
fn rule_702_131d_effects_apply_before_triggers_are_checked() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::creature()
                        .you_control()
                        .min_power_amount(Amount::Fixed(3)),
                ),
                vec![],
                Effect::gain_life(1),
            )
            .with_text(
                "Whenever a creature with power 3 or greater you control enters, you gain 1 life.",
            ),
        );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P0, &forests(8))
        .card_in_hand(P0, swordtooth())
        .build();
    let card = s.find_in_hand_named(P0, "Test Swordtooth").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.player(P0).citys_blessing);
    assert_eq!(s.stack.len(), 1, "the watcher triggered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 702.131a: an ascend spell gives the blessing as it resolves, so
/// the rest of it sees it; with fewer than ten permanents it doesn't.
#[test]
fn rule_702_131a_spell_ascend_as_it_resolves() {
    for (lands, blessed, drawn) in [(10, true, 3), (9, false, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &forests(lands))
            .card_in_hand(P0, secrets())
            .unknown_library(P0, 5)
            .build();
        let card = s.find_in_hand_named(P0, "Test Secrets").unwrap();
        let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
        // Rulings: not before it resolves.
        assert!(!s.player(P0).citys_blessing);
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).citys_blessing, blessed, "{lands} lands");
        assert_eq!(s.player(P0).hand.len(), drawn, "{lands} lands");
    }
}
