use crate::ids::PANOPTIC_PROJEKTOR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Panoptic Projektor: {T}: The next face-down creature spell you cast this turn costs {3} less to cast.
// If turning a face-down permanent face up causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PANOPTIC_PROJEKTOR, "Panoptic Projektor", "{4}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::NextSpellThisTurn {
                    spells: ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .face_down(true),
                    ability: Box::new(Ability::CostsLess {
                        amount: 3,
                        per: None,
                        condition: None,
                    }),
                },
            )
            .with_text(
                "{T}: The next face-down creature spell you cast this turn costs {3} less to cast.",
            ),
        )
        // Rule 603.2d.
        .with_ability(Ability::Static(
            StaticAbility::triggers_additional_time_caused_by(
                ObjectFilter::permanent().you_control(),
                EventFilter::new(EventKind::TurnedFaceUp),
            ),
        ))
}
