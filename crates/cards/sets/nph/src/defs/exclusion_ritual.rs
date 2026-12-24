use crate::ids::EXCLUSION_RITUAL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, SharedQuality, TargetSpec};

// Exclusion Ritual: Imprint — When this enchantment enters, exile target nonland permanent.
// Players can't cast spells with the same name as the exiled card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EXCLUSION_RITUAL, "Exclusion Ritual", "{4}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().not_type(mtg_engine_core::card::CardType::Land),
                )],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("Imprint — When this enchantment enters, exile target nonland permanent."),
        )
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().shares(
                SharedQuality::Name,
                ObjectFilter::card_in_exile().exiled_with_source(),
            ),
            casters: Who::Any,
        }))
}
