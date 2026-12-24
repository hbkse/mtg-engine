use crate::ids::ELITE_INTERCEPTOR_REJOINDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elite Interceptor: This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Rejoinder: You may tap or untap target creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_INTERCEPTOR_REJOINDER,
        "Elite Interceptor",
        "{W}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(ELITE_INTERCEPTOR_REJOINDER, "Rejoinder", "{1}{W}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Optional {
                    effect: Box::new(Effect::ChoiceOf(vec![
                        Effect::Tap(Objects::Target(0)),
                        Effect::Untap(Objects::Target(0)),
                    ])),
                },
                Effect::draw(1),
            ]),
        ),
    )
}
