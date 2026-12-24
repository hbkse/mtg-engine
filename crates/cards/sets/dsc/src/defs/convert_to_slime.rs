use crate::helpers::*;
use crate::ids::CONVERT_TO_SLIME;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Convert to Slime: Destroy up to one target artifact, up to one target creature, and up to one target enchantment.
// Delirium — Then if there are four or more card types among cards in your graveyard, create an X/X green Ooze creature token, where X is the total mana value of permanents destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONVERT_TO_SLIME, "Convert to Slime", "{3}{B}{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact)).optional(),
            TargetSpec::creature().optional().separate_word(),
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Enchantment))
                .optional()
                .separate_word(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget),
            Effect::when(
                delirium(),
                Effect::sized_tokens(
                    token("dsc", token_ids::OOZE_X_X_GREEN),
                    Amount::Fixed(1),
                    // Rule 608.2h: each as it last existed on the
                    // battlefield, not the card it became.
                    Amount::Aggregate {
                        over: Objects::InEvents {
                            event: Box::new(EventFilter::new(EventKind::Destroyed)),
                            window: Window::ThisResolution,
                            role: EventRole::Object,
                        },
                        what: Aggregate::TotalManaValue,
                    },
                ),
            ),
        ]),
    )
}
