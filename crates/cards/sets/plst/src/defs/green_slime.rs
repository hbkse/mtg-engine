use crate::helpers::*;
use crate::ids::GREEN_SLIME;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{
    ControllerFilter, FilterZone, ObjectFilter, TargetFilter, TargetSpec,
};

// Green Slime: Flash
// When this creature enters, counter target activated or triggered ability from an artifact or enchantment source. If a permanent's ability is countered this way, destroy that permanent.
// Foretell {G} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GREEN_SLIME, "Green Slime", "{2}{G}", &["Ooze"], 2, 2)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::with_filter(
                    TargetFilter::stack_ability(ControllerFilter::Any).from_source(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .any_type(&[CardType::Artifact, CardType::Enchantment]),
                    ),
                )],
                Effect::seq(vec![
                    Effect::counter(0),
                    // Rule 113.7a: the ability's source, if it's still on
                    // the battlefield.
                    Effect::Destroy(Objects::CounteredAbilitySources),
                ]),
            )
            .with_text("When this creature enters, counter target activated or triggered ability from an artifact or enchantment source. If a permanent's ability is countered this way, destroy that permanent."),
        )
        .with_ability(Ability::foretell("{G}"))
}
