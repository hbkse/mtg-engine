use crate::ids::PARADOX_ENGINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Paradox Engine: Whenever you cast a spell, untap all nonland permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PARADOX_ENGINE, "Paradox Engine", "{5}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell()),
                vec![],
                Effect::Untap(Objects::Matching(
                    ObjectFilter::permanent()
                        .not_type(CardType::Land)
                        .you_control(),
                )),
            )
            .with_text("Whenever you cast a spell, untap all nonland permanents you control."),
        )
}
