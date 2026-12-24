use crate::ids::PRINCESS_YUE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Princess Yue: When Princess Yue dies, if she was a nonland creature, return this card to the battlefield tapped under your control. She's a land named Moon. She gains "{T}: Add {C}." (She's still legendary.)
// {T}: Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRINCESS_YUE,
        "Princess Yue",
        "{2}{U}",
        &["Human", "Noble", "Ally"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Judged as she last existed on the battlefield (603.10a).
            Trigger::dies(
                ObjectFilter::attached_self()
                    .with_type(CardType::Creature)
                    .not_type(CardType::Land),
            ),
            vec![],
            Effect::seq(vec![
                // Rule 611.2e: she enters as the land.
                Effect::EntersWith {
                    what: Objects::Triggering,
                    changes: CharacteristicChanges {
                        set_types: Some(vec![CardType::Land]),
                        set_name: Some("Moon".into()),
                        add_abilities: vec![Ability::tap_for_mana(ManaType::Colorless)],
                        ..Default::default()
                    },
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            ]),
        )
        .with_text("When Princess Yue dies, if she was a nonland creature, return this card to the battlefield tapped under your control. She's a land named Moon. She gains \"{T}: Add {C}.\" (She's still legendary.)"),
    )
    .with_ability(Ability::activated(vec![Cost::Tap], vec![], Effect::scry(2)).with_text("{T}: Scry 2."))
}
