use crate::ids::GLITTERFANG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::turn::Step;

// Glitterfang: Haste
// At the beginning of the end step, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLITTERFANG, "Glitterfang", "{R}", &["Spirit"], 1, 1)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text(
                "At the beginning of the end step, return this creature to its owner's hand.",
            ),
        )
}
