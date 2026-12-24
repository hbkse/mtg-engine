use crate::helpers::*;
use crate::ids::GALVANIC_KEY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Galvanic Key: Flash
// {3}, {T}: Untap target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GALVANIC_KEY, "Galvanic Key", "{2}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("{3}, {T}: Untap target artifact."),
        )
}
