//! Splice (rule 702.47): cards revealed from hand as a spell is cast, whose
//! text it gains.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::queries::{self, TargetQuery};
use mtg_engine::*;

fn hand(s: &GameState, card: &OracleId) -> ObjectId {
    s.find_in_hand(P0, card).unwrap()
}

fn splicing(cards: &[ObjectId]) -> Payment {
    Payment {
        additional: cards.iter().map(|c| AdditionalCost::Splice(*c)).collect(),
        ..Payment::from_pool()
    }
}

/// Consuming Vortex, Glacial Ray and Evermind in hand, with mana for all.
fn arcane() -> Scenario {
    Scenario::new()
        .hand(P0, &[CONSUMING_VORTEX, GLACIAL_RAY, EVERMIND])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 4)
}

fn cast_vortex(
    s: &GameState,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    try_cast(s, P0, &CONSUMING_VORTEX, targets, payment)
}

#[test]
fn a_spell_does_what_the_cards_spliced_onto_it_do_after_its_own() {
    let s = arcane().build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let (ray, evermind) = (hand(&s, &GLACIAL_RAY), hand(&s, &EVERMIND));
    let s = cast_vortex(
        &s,
        vec![Target::Object(giant), Target::Object(bears)],
        splicing(&[ray, evermind]),
    )
    .unwrap();
    // {1}{U}, {1}{R} and {1}{U}; the cards stay in hand, revealed.
    assert_eq!(s.player(P0).mana_pool.units.len(), 2);
    assert!(s.visible_to(ray, P1) && s.visible_to(evermind, P1));
    let spell = spell_at(&s, 0);
    // Rule 702.47c: no other characteristic changes.
    let c = s.characteristics(spell).unwrap();
    assert_eq!(c.name, "Consuming Vortex");
    assert_eq!(c.colors, vec![Color::Blue]);
    assert_eq!(c.mana_value(), 2);
    // Rule 702.47e and the saved state: it keeps the text there.
    let saved: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(saved, s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(!s.visible_to(ray, P1));
    let vortex = s.player(P0).graveyard[0];
    let printed = s.object(vortex).unwrap().card.abilities.len();
    assert_eq!(printed, 2);
}

#[test]
fn what_cant_be_spliced() {
    let s = arcane().hand(P0, &[SHOCK]).build();
    let bears = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    let ray = hand(&s, &GLACIAL_RAY);
    let vortex = hand(&s, &CONSUMING_VORTEX);
    // Rule 702.47b: once each.
    assert!(cast_vortex(&s, vec![bears, bears, bears], splicing(&[ray, ray])).is_err());
    // Its target is required.
    assert!(cast_vortex(&s, vec![bears], splicing(&[ray])).is_err());
    // Not onto itself, nor a card without splice, nor onto a spell that
    // isn't Arcane.
    assert!(cast_vortex(&s, vec![bears, bears], splicing(&[vortex])).is_err());
    assert!(cast_vortex(&s, vec![bears], splicing(&[hand(&s, &SHOCK)])).is_err());
    assert!(try_cast(&s, P0, &SHOCK, vec![bears, bears], splicing(&[ray])).is_err());
    // Each "target" is its own: the same creature twice is fine.
    assert!(cast_vortex(&s, vec![bears, bears], splicing(&[ray])).is_ok());
    // The cost must be paid.
    let poor = Scenario::new()
        .hand(P0, &[CONSUMING_VORTEX, GLACIAL_RAY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = Target::Object(poor.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    let ray = hand(&poor, &GLACIAL_RAY);
    assert!(cast_vortex(&poor, vec![bears, bears], splicing(&[ray])).is_err());
}

#[test]
fn it_resolves_with_one_legal_target_and_not_with_none() {
    // Rule 702.47d.
    let s = arcane().build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cards = [hand(&s, &GLACIAL_RAY), hand(&s, &EVERMIND)];
    let gone = |s: &GameState, id: ObjectId| {
        let mut s = s.clone();
        s.object_mut(id).unwrap().card = std::sync::Arc::new(CardDefinition::artifact(
            OracleId::new("test-rock"),
            "Rock",
            "{1}",
        ));
        s
    };
    let cast = cast_vortex(
        &s,
        vec![Target::Object(giant), Target::Object(bears)],
        splicing(&cards),
    )
    .unwrap();
    let one = resolve_top(&gone(&cast, giant));
    assert!(one.object(giant).unwrap().is_on_battlefield());
    assert!(one.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(one.player(P0).hand.len(), 3);
    let none = resolve_top(&gone(&gone(&cast, giant), bears));
    assert_eq!(none.player(P0).hand.len(), 2);
}

#[test]
fn a_copy_of_the_spell_has_the_spliced_text() {
    // Rule 707.10.
    let twin = CardDefinition::instant(OracleId::new("test-twin"), "Test Twin", "{U}")
        .spell(vec![TargetSpec::spell()], Effect::copy_spell(0));
    let s = arcane().card_in_hand(P0, twin.clone()).build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let evermind = hand(&s, &EVERMIND);
    let s = cast_vortex(&s, vec![Target::Object(bears)], splicing(&[evermind])).unwrap();
    let vortex = spell_at(&s, 0);
    let s = try_cast(
        &s,
        P0,
        &twin.oracle_id.clone().unwrap(),
        vec![Target::Object(vortex)],
        Payment::from_pool(),
    )
    .unwrap();
    let mut s = resolve_top(&s);
    while s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    }
    let s = resolve_stack(&s);
    // One card from the copy; the original has no target left.
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn costs_that_arent_mana() {
    let s = Scenario::new()
        .hand(P0, &[GLACIAL_RAY, TORRENT_OF_STONE, ROAR_OF_JUKAI])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = Target::Object(s.find_on_battlefield(P1, &HILL_GIANT).unwrap());
    let mountains: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype("Mountain"))
        .collect();
    let mut payment = splicing(&[hand(&s, &TORRENT_OF_STONE), hand(&s, &ROAR_OF_JUKAI)]);
    let ray = |payment: Payment| {
        try_cast(
            &s,
            P0,
            &GLACIAL_RAY,
            vec![Target::Player(P1), giant],
            payment,
        )
    };
    payment
        .additional
        .push(AdditionalCost::Sacrifice(mountains[0]));
    assert!(ray(payment.clone()).is_err());
    let mut twice = payment.clone();
    twice
        .additional
        .push(AdditionalCost::Sacrifice(mountains[0]));
    assert!(ray(twice).is_err());
    payment
        .additional
        .push(AdditionalCost::Sacrifice(mountains[1]));
    let cast = ray(payment).unwrap();
    assert_eq!(cast.player(P1).life, 25);
    assert_eq!(cast.permanents_controlled_by(P0).len(), 1);
    let s = resolve_top(&cast);
    assert_eq!(s.player(P1).life, 23);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn any_number_of_targets_with_a_spliced_target() {
    let storm = CardDefinition::instant(OracleId::new("test-storm"), "Test Storm", "{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::Tap(Objects::EachTarget),
        );
    let s = arcane().card_in_hand(P0, storm.clone()).build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ray = hand(&s, &GLACIAL_RAY);
    let id = storm.oracle_id.clone().unwrap();
    let options =
        queries::target_options(&s, P0, &TargetQuery::spell(hand(&s, &id)).splice(vec![ray]))
            .unwrap();
    // The number that varies is announced last.
    assert_eq!(options.len(), 2);
    assert!(!options[0].any_number && options[1].any_number);
    for creatures in [vec![], vec![bears], vec![bears, giant]] {
        let targets = std::iter::once(Target::Player(P1))
            .chain(creatures.iter().map(|c| Target::Object(*c)))
            .collect();
        let s = resolve_top(&try_cast(&s, P0, &id, targets, splicing(&[ray])).unwrap());
        assert_eq!(s.player(P1).life, 18);
        for c in [bears, giant] {
            assert_eq!(s.object(c).unwrap().tapped, creatures.contains(&c));
        }
    }
}

#[test]
fn onto_a_modal_spell() {
    // "Splice onto instant or sorcery {U}": each chosen mode sees its own
    // targets, then the spliced card's.
    let splicer = CardDefinition::instant(OracleId::new("test-splicer"), "Test Splicer", "{U}")
        .spell(vec![TargetSpec::player()], Effect::damage(1, 0))
        .with_ability(Ability::splice_onto(
            ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
            vec![Cost::Mana(ManaCost::parse("{U}").unwrap())],
        ));
    let modal = CardDefinition::instant(OracleId::new("test-modal"), "Test Modal", "{U}")
        .modal(vec![
            (
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            ),
            (vec![TargetSpec::creature()], Effect::damage(1, 0)),
        ])
        .with_ability(Ability::entwine("{U}"));
    let s = arcane()
        .card_in_hand(P0, splicer.clone())
        .card_in_hand(P0, modal.clone())
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = hand(&s, modal.oracle_id.as_ref().unwrap());
    let spliced = hand(&s, splicer.oracle_id.as_ref().unwrap());
    let action = GameAction::cast(P0, card)
        .modes(vec![0, 1])
        .targets(vec![
            Target::Object(bears),
            Target::Object(giant),
            Target::Player(P1),
        ])
        .payment(splicing(&[spliced]))
        .build();
    let s = act(&s, action);
    assert_eq!(s.player(P0).mana_pool.units.len(), 5);
    let s = resolve_top(&s);
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(s.object(giant).unwrap().damage, 1);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn clients_are_told_what_can_be_spliced() {
    let s = arcane().hand(P0, &[TORRENT_OF_STONE]).build();
    let vortex = hand(&s, &CONSUMING_VORTEX);
    let info = queries::cast_info(&s, vortex, false).unwrap();
    let options: Vec<(ObjectId, &str)> = info
        .splice
        .iter()
        .map(|o| (o.card, o.cost.as_str()))
        .collect();
    assert_eq!(options.len(), 3);
    assert_eq!(options[0], (hand(&s, &GLACIAL_RAY), "{1}{R}"));
    // Two Mountains to sacrifice.
    assert!(!info.splice[2].costs.is_empty());
    for o in &info.splice {
        assert_readable("splice", &o.label);
    }
    let targets = queries::target_options(
        &s,
        P0,
        &TargetQuery::spell(vortex).splice(vec![hand(&s, &GLACIAL_RAY)]),
    )
    .unwrap();
    assert_eq!(targets.len(), 2);
    // Any target: the players too.
    assert!(targets[1].legal.contains(&Target::Player(P1)));
}

/// "Splice onto instant or sorcery {U}": you gain 1 life.
fn any_splicer() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-any-splicer"), "Any Splicer", "{U}")
        .spell(vec![], Effect::gain_life(1))
        .with_ability(Ability::splice_onto(
            ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
            vec![Cost::Mana(ManaCost::parse("{U}").unwrap())],
        ))
}

#[test]
fn onto_a_spell_whose_text_or_face_is_another() {
    // Rules 702.96b / 716.3b: overload and an Adventure, whose text the
    // spell has only on the stack, keep the spliced text there.
    let overload = CardDefinition::instant(OracleId::new("test-overload"), "Test Overload", "{U}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_overload(
            "{U}",
            Effect::Tap(Objects::Matching(ObjectFilter::creature())),
        );
    let s = arcane()
        .card_in_hand(P0, any_splicer())
        .card_in_hand(P0, overload)
        .build();
    let splicer = hand(&s, &OracleId::new("test-any-splicer"));
    let payment = Payment {
        alternative: Some(AlternativeCost::Overload),
        ..splicing(&[splicer])
    };
    let s = try_cast(&s, P0, &OracleId::new("test-overload"), vec![], payment).unwrap();
    assert_eq!(s.player(P0).mana_pool.units.len(), 6);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn a_revealed_card_may_leave_the_hand() {
    // Rule 702.47a: the spell has the text; the card may pay a cost.
    let costly = CardDefinition::instant(OracleId::new("test-costly"), "Test Costly", "{U}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::AdditionalCost(Cost::DiscardMatching(
            ObjectFilter::card_in_hand(),
        )))
        .spell(vec![], Effect::gain_life(1));
    let s = arcane().card_in_hand(P0, costly).build();
    let evermind = hand(&s, &EVERMIND);
    let mut payment = splicing(&[evermind]);
    payment.additional.push(AdditionalCost::Discard(evermind));
    let s = try_cast(&s, P0, &OracleId::new("test-costly"), vec![], payment).unwrap();
    assert!(s.find_in_hand(P0, &EVERMIND).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn the_spell_is_the_source_of_the_spliced_text() {
    // Rule 702.47c: blue Consuming Vortex deals Glacial Ray's damage.
    let s = arcane()
        .permanent(
            P1,
            CardDefinition::creature(OracleId::new("test-guard"), "Guard", "{1}", &[], 2, 2)
                .with_ability(Ability::ProtectionFrom(
                    ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
                )),
        )
        .build();
    let guard = s.find_on_battlefield_named(P1, "Guard").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ray = hand(&s, &GLACIAL_RAY);
    let s = cast_vortex(
        &s,
        vec![Target::Object(bears), Target::Object(guard)],
        splicing(&[ray]),
    )
    .unwrap();
    assert!(
        resolve_top(&s)
            .find_on_battlefield_named(P1, "Guard")
            .is_none()
    );
}

#[test]
fn an_optional_target_before_the_spliced_one() {
    let two = CardDefinition::instant(OracleId::new("test-two"), "Test Two", "{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![
                TargetSpec::creature().optional(),
                TargetSpec::creature().optional(),
            ],
            Effect::Tap(Objects::EachTarget),
        );
    let id = two.oracle_id.clone().unwrap();
    let s = arcane().card_in_hand(P0, two).build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let targets = vec![
        Target::Object(bears),
        Target::Unchosen,
        Target::Object(giant),
    ];
    let s = try_cast(&s, P0, &id, targets, splicing(&[hand(&s, &GLACIAL_RAY)])).unwrap();
    let s = resolve_top(&s);
    assert!(s.object(bears).unwrap().tapped && !s.object(giant).unwrap().tapped);
    assert_eq!(s.object(bears).unwrap().damage, 0);
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

#[test]
fn a_spliced_delayed_effect_and_payment_see_their_own_target() {
    // "You may pay {U}. If you do, tap target creature" and "destroy it at
    // the beginning of the next end step", each after the spell's target.
    let splicer = CardDefinition::instant(OracleId::new("test-late"), "Late", "{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: ManaCost::parse("{U}").unwrap(),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::Tap(Objects::Target(0)))),
                    otherwise: None,
                },
                Effect::Delayed {
                    at: mtg_engine::state::DelayedAt::NextEndStep,
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_ability(Ability::splice_onto_arcane("{U}"));
    let id = splicer.oracle_id.clone().unwrap();
    let s = arcane().card_in_hand(P0, splicer).build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = try_cast(
        &s,
        P0,
        &GLACIAL_RAY,
        vec![Target::Player(P1), Target::Object(giant)],
        splicing(&[hand(&s, &id)]),
    )
    .unwrap();
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert!(s.object(giant).unwrap().tapped);
    let s = resolve_stack(&advance_until(&s, |s| s.turn.step == Step::End));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.object(bears).unwrap().is_on_battlefield());
}
