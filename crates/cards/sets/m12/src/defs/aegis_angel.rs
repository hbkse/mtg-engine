use crate::ids::AEGIS_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aegis Angel: Flying
// When this creature enters, another target permanent gains indestructible for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AEGIS_ANGEL, "Aegis Angel", "{4}{W}{W}", &["Angel"], 5, 5)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::permanent().other())],
                // Rule 611.2b: the duration ends when you stop controlling
                // this creature.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::gain_keyword(Objects::Target(0), Indestructible)),
                },
            )
            .with_text("When this creature enters, another target permanent gains indestructible for as long as you control this creature."),
        )
}
