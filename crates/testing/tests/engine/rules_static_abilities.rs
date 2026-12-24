//! Static abilities apply continuously (rule 611.3), including to a
//! permanent as it enters (611.3c), and cost changes are locked in once a
//! spell is cast (601.8).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::stack::StackSource;
use mtg_engine::*;

#[test]
fn a_static_ability_applies_as_a_permanent_enters() {
    // Rule 611.3c: Arahbo's +1/+1 applies as Regal Caracal enters, so the
    // 3/3 is a 4/4 when Garruk's Uprising checks for power 4 or greater.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 5)
        .battlefield(P0, &[ARAHBO_THE_FIRST_FANG, GARRUKS_UPRISING])
        .hand(P0, &[REGAL_CARACAL])
        .library(P0, &[FOREST])
        .build();
    let uprising = s.find_on_battlefield(P0, &GARRUKS_UPRISING).unwrap();
    let s = resolve_top(&cast(&s, P0, &REGAL_CARACAL, vec![], Payment::from_pool()));
    assert!(
        s.stack.iter().any(
            |e| matches!(&e.source, StackSource::Ability { source, .. } if *source == uprising)
        ),
        "Garruk's Uprising triggered"
    );
}

#[test]
fn a_cost_increase_doesnt_affect_a_spell_already_cast() {
    // Rule 601.8: Lightning Bolt was cast for {R}; Thalia arriving while
    // it's on the stack doesn't change its cost, and it resolves.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = Scenario::new()
        .battlefield(P1, &[THALIA_GUARDIAN_OF_THRABEN])
        .add_to(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Rules 604.1 / 613.1f: "lands each player controls have shroud as long as
/// that player controls three or fewer lands": judged for each land's own
/// controller, all the time.
#[test]
fn rule_604_1_an_ability_while_its_controller_has_few_enough() {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    let prayers = CardDefinition::enchantment(OracleId::new("test-prayers"), "Prayers", "{0}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: lands().supertype(Supertype::Basic).amount_for_it_at_least(
                Amount::Minus(
                    Box::new(Amount::Fixed(3)),
                    Box::new(Amount::Aggregate {
                        over: Objects::Matching(
                            lands().controlled_by(ControllerFilter::ItsController),
                        ),
                        what: Aggregate::Count,
                    }),
                ),
                0,
            ),
            ability: Box::new(Ability::Keyword(Keyword::Shroud)),
        }));
    let s = Scenario::new()
        .permanent(P0, prayers)
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P1, &[ISLAND; 4])
        .hand(P0, &[MOUNTAIN])
        .build();
    let shrouded = |s: &GameState, p: PlayerId, card: &OracleId| {
        s.has_keyword(s.find_on_battlefield(p, card).unwrap(), Keyword::Shroud)
    };
    assert!(shrouded(&s, P0, &FOREST));
    assert!(!shrouded(&s, P1, &ISLAND));
    let s = play_land(&s, P0, &MOUNTAIN);
    assert!(!shrouded(&s, P0, &FOREST));
    assert!(!shrouded(&s, P0, &MOUNTAIN));
}

/// Rules 611.3b / 613.7a: "if this enchantment leaves the battlefield, this
/// effect continues until end of turn": for what enters later too, in the
/// order it had, and not after the turn.
#[test]
fn an_effect_can_go_on_until_end_of_turn_without_its_source() {
    let artifacts = || ObjectFilter::permanent().with_type(CardType::Artifact);
    let grant = |k| StaticAbility::GrantAbility {
        filter: artifacts(),
        ability: Box::new(Ability::Keyword(k)),
    };
    let song = CardDefinition::enchantment(OracleId::new("test-song"), "Song", "{0}")
        .with_ability(Ability::Static(grant(Keyword::Flying)))
        .with_ability(Ability::Static(StaticAbility::ContinuesUntilEndOfTurn {
            effect: Box::new(grant(Keyword::Flying)),
        }));
    // Entered after the song: it still has the last word on abilities.
    let silence = CardDefinition::enchantment(OracleId::new("test-silence"), "Silence", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: artifacts().named("Quiet Orb"),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            },
        }));
    let orb = |name: &str| CardDefinition::artifact(OracleId::new(name), name, "{0}");
    let s = Scenario::new()
        .permanent(P0, song)
        .permanent(P0, silence)
        .permanent(P1, orb("Orb"))
        .permanent(P1, orb("Quiet Orb"))
        .card_in_hand(P0, orb("Later Orb"))
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P1, 3)
        .build();
    let flies = |s: &GameState, p, name: &str| {
        s.has_keyword(
            s.find_on_battlefield_named(p, name).unwrap(),
            Keyword::Flying,
        )
    };
    assert!(flies(&s, P1, "Orb") && !flies(&s, P1, "Quiet Orb"));
    let target = vec![Target::Object(
        s.find_on_battlefield_named(P0, "Song").unwrap(),
    )];
    let s = resolve_top(&cast(&s, P0, &DISENCHANT, target, Payment::from_pool()));
    let later = OracleId::new("Later Orb");
    let s = resolve_top(&cast(&s, P0, &later, vec![], Payment::default()));
    assert!(flies(&s, P1, "Orb") && flies(&s, P0, "Later Orb"));
    assert!(!flies(&s, P1, "Quiet Orb"));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!flies(&s, P1, "Orb") && !flies(&s, P0, "Later Orb"));
    assert!(s.command.is_empty());
}
