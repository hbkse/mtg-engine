use crate::helpers::*;
use crate::ids::HEMATITE_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;

// Hematite Golem: {1}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEMATITE_GOLEM, "Hematite Golem", "{4}", &["Golem"], 1, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(2, 0))
                .with_text("{1}{R}: This creature gets +2/+0 until end of turn."),
        )
}
