//! Champion (keyword ability 702.72): "When this enters, sacrifice it
//! unless you exile another [object] you control" and "When this leaves the
//! battlefield, return the exiled card to the battlefield under its owner's
//! control"; "championed" (702.72c).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn champion() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-champion"),
        "Champion",
        "{0}",
        &["Faerie"],
        4,
        4,
    )
    .champion(ObjectFilter::creature(), "a creature")
    .with_ability(
        Ability::triggered(
            Trigger::championed(ObjectFilter::creature().subtype("Bear")),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(3),
            },
        )
        .with_text("When a Bear is championed with this creature, you gain 3 life."),
    )
}

fn entered(s: &GameState) -> GameState {
    let id = s.find_in_hand_named(P0, "Champion").unwrap();
    // The spell resolves; its enters trigger goes on the stack.
    resolve_top(&cast_from(s, P0, id, vec![], Payment::default()).unwrap())
}

fn kill_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-kill"), "Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// Rules 702.72a-c: the chosen creature is exiled and championed; when the
/// champion leaves, it returns under its owner's control.
#[test]
fn rule_702_72a_champion_exiles_and_returns() {
    let s = Scenario::new()
        .card_in_hand(P0, champion())
        .card_in_hand(P0, kill_spell())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = entered(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_prompt_readable("champion", &s);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(exiled(&s, &GRIZZLY_BEARS));
    let champ = s.find_on_battlefield_named(P0, "Champion").unwrap();
    // Rule 702.72c: the Bear was championed with it.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    // It leaves; the card returns.
    let kill = s.find_in_hand_named(P0, "Kill").unwrap();
    let s = cast_from(
        &s,
        P0,
        kill,
        vec![Target::Object(champ)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rule 702.72a: with no other matching permanent, the champion is
/// sacrificed.
#[test]
fn rule_702_72a_nothing_to_champion_sacrifices_it() {
    let s = Scenario::new().card_in_hand(P0, champion()).build();
    let s = resolve_top(&entered(&s));
    assert!(s.find_on_battlefield_named(P0, "Champion").is_none());
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Champion")
    );
}

/// Rule 702.72a: "unless you exile": choosing nothing sacrifices it.
#[test]
fn rule_702_72a_declining_sacrifices_it() {
    let s = Scenario::new()
        .card_in_hand(P0, champion())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&entered(&s));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield_named(P0, "Champion").is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rules 702.72b / 607.2a: if the champion leaves the battlefield before
/// its enters trigger resolves, its leaves trigger returns nothing, and
/// the card the enters trigger then exiles stays exiled.
#[test]
fn rule_702_72b_champion_gone_before_the_exile_keeps_the_card_exiled() {
    let s = Scenario::new()
        .card_in_hand(P0, champion())
        .card_in_hand(P0, kill_spell())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = entered(&s);
    let champ = s.find_on_battlefield_named(P0, "Champion").unwrap();
    let kill = s.find_in_hand_named(P0, "Kill").unwrap();
    let s = cast_from(
        &s,
        P0,
        kill,
        vec![Target::Object(champ)],
        Payment::default(),
    )
    .unwrap();
    // Kill, then the leaves trigger (nothing to return).
    let s = resolve_top(&resolve_top(&s));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    let s = resolve_stack(&s);
    assert!(exiled(&s, &GRIZZLY_BEARS));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

fn exiled(s: &GameState, card: &OracleId) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}
