use crate::ids::SLEEPER_DART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sleeper Dart: When this artifact enters, draw a card.
// {T}, Sacrifice this artifact: Target creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SLEEPER_DART, "Sleeper Dart", "{2}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            )
            .with_text("{T}, Sacrifice this artifact: Target creature doesn't untap during its controller's next untap step."),
        )
}
