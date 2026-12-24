use crate::helpers::*;
use crate::ids::VOLTAIC_CONSTRUCT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Voltaic Construct: {2}: Untap target artifact creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLTAIC_CONSTRUCT,
        "Voltaic Construct",
        "{4}",
        &["Golem", "Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{2}: Untap target artifact creature."),
    )
}
