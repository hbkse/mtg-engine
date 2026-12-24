use crate::ids::ROOFTOP_NUISANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rooftop Nuisance: Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When you do, copy this spell and you may choose a new target for the copy.)
// Tap target creature. It doesn't untap during its controller's next untap step.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROOFTOP_NUISANCE, "Rooftop Nuisance", "{2}{U}")
        .with_ability(Ability::casualty(1))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                Effect::draw(1),
            ]),
        )
}
