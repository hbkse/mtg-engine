use crate::helpers::*;
use crate::ids::ARBITER_OF_THE_IDEAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Arbiter of the Ideal: Flying
// Inspired — Whenever this creature becomes untapped, reveal the top card of your library. If it's an artifact, creature, or land card, you may put it onto the battlefield with a manifestation counter on it. That permanent is an enchantment in addition to its other types.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        ARBITER_OF_THE_IDEAL,
        "Arbiter of the Ideal",
        "{4}{U}{U}",
        &["Sphinx"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::when(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().any_type(&[
                            CardType::Artifact,
                            CardType::Creature,
                            CardType::Land,
                        ]),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            // Rule 611.2e: it's an enchantment as it enters.
                            Effect::EntersWith {
                                what: top(),
                                changes: CharacteristicChanges {
                                    add_types: vec![CardType::Enchantment],
                                    ..Default::default()
                                },
                            },
                            Effect::PutOntoBattlefield {
                                what: top(),
                                owner_controls: false,
                                tapped: false,
                                counters: vec![(named("manifestation"), Amount::Fixed(1))],
                                under: None,
                                attached_to: None,
                            },
                        ])),
                    },
                ),
            ]),
        )
        .with_text("Inspired — Whenever this creature becomes untapped, reveal the top card of your library. If it's an artifact, creature, or land card, you may put it onto the battlefield with a manifestation counter on it. That permanent is an enchantment in addition to its other types."),
    )
}
