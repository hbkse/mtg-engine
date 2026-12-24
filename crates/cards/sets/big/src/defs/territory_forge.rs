use crate::ids::TERRITORY_FORGE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Territory Forge: When this artifact enters, if you cast it, exile target artifact or land.
// This artifact has all activated abilities of the exiled card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TERRITORY_FORGE, "Territory Forge", "{4}{R}")
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::YouCastIt,
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .with_type(CardType::Land),
                )],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("When this artifact enters, if you cast it, exile target artifact or land."),
        )
        // Rule 613.1f: an ability-adding effect.
        .with_ability(Ability::Static(StaticAbility::has_abilities_of(
            ObjectFilter::card_in_exile().exiled_with_source(),
            false,
        )))
}
