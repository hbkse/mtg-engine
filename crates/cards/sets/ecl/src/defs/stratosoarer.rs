use crate::ids::STRATOSOARER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stratosoarer: Flying
// When this creature enters, target creature gains flying until end of turn.
// Basic landcycling {1}{U} ({1}{U}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(STRATOSOARER, "Stratosoarer", "{4}{U}", &["Elemental"], 3, 5)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Flying),
            )
            .with_text(
                "When this creature enters, target creature gains flying until end of turn.",
            ),
        )
        .with_ability(Ability::typecycling("Basic land", "{1}{U}"))
}
