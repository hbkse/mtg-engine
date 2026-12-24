use crate::ids::FROST_WALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Frost Walker: When this creature becomes the target of a spell or ability, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FROST_WALKER, "Frost Walker", "{1}{U}", &["Elemental"], 4, 1)
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text(
                "When this creature becomes the target of a spell or ability, sacrifice it.",
            ),
        )
}
