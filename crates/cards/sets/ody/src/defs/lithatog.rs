use crate::ids::LITHATOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Lithatog: Sacrifice an artifact: This creature gets +1/+1 until end of turn.
// Sacrifice a land: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LITHATOG, "Lithatog", "{1}{R}{G}", &["Atog"], 1, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("Sacrifice an artifact: This creature gets +1/+1 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("Sacrifice a land: This creature gets +1/+1 until end of turn."),
        )
}
