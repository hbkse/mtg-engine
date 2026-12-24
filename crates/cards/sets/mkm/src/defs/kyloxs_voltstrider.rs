use crate::ids::KYLOXS_VOLTSTRIDER;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Kylox's Voltstrider: Collect evidence 6: This Vehicle becomes an artifact creature until end of turn.
// Whenever this Vehicle attacks, you may cast an instant or sorcery spell from among cards exiled with it. If that spell would be put into a graveyard, put it on the bottom of its owner's library instead.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KYLOXS_VOLTSTRIDER, "Kylox's Voltstrider", "{1}{U}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        // Rule 607.2a: the cards exiled to collect evidence are exiled with
        // it, for the attack trigger.
        .with_ability(
            Ability::activated(
                vec![Cost::collect_evidence(6)],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("Collect evidence 6: This Vehicle becomes an artifact creature until end of turn."),
        )
        .with_ability(
            // Rule 608.2g: cast while the trigger resolves, paying its
            // costs (timing ignored); 400.7h / 614.1a: the rest of the
            // effect gives the spell it became the replacement.
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::CastAnyNumber {
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile()
                                .exiled_with_source()
                                .any_type(&[CardType::Instant, CardType::Sorcery]),
                        ),
                        free: false,
                        play_lands: false,
                        spells: None,
                        max_total_mana_value: None,
                        exiled_instead_of_graveyard: false,
                        max: Some(1),
                    },
                    Effect::Continuous {
                        what: Objects::CastThisWay,
                        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Static(
                            StaticAbility::Replace {
                                event: ProposedEvent::PutIntoGraveyard {
                                    what: ObjectFilter::spell().this(),
                                },
                                instead: Instead::PutOnBottomOfLibrary,
                            },
                        ))),
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("Whenever this Vehicle attacks, you may cast an instant or sorcery spell from among cards exiled with it. If that spell would be put into a graveyard, put it on the bottom of its owner's library instead."),
        )
        .with_ability(Ability::crew(2))
}
