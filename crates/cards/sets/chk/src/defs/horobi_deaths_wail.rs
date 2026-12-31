use crate::ids::HOROBI_DEATHS_WAIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Horobi, Death's Wail: Flying
// Whenever a creature becomes the target of a spell or ability, destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOROBI_DEATHS_WAIL,
        "Horobi, Death's Wail",
        "{2}{B}{B}",
        &["Spirit"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::creature(), Who::Any),
            vec![],
            Effect::Destroy(Objects::TriggeringOther),
        )
        .with_text(
            "Whenever a creature becomes the target of a spell or ability, destroy that creature.",
        ),
    )
}
