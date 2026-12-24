use crate::ids::GHOSTLY_TOUCH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghostly Touch: Enchant creature
// Enchanted creature has "Whenever this creature attacks, you may tap or untap target permanent."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GHOSTLY_TOUCH,
        "Ghostly Touch",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Optional {
                    effect: Box::new(Effect::ChoiceOf(vec![
                        Effect::Tap(Objects::Target(0)),
                        Effect::Untap(Objects::Target(0)),
                    ])),
                },
            )
            .with_text("Whenever this creature attacks, you may tap or untap target permanent."),
        ),
    }))
}
