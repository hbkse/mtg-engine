use crate::helpers::*;
use crate::ids::PEWTER_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Pewter Golem: {1}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PEWTER_GOLEM, "Pewter Golem", "{5}", &["Golem"], 4, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}")],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{1}{B}: Regenerate this creature."),
        )
}
