use crate::helpers::*;
use crate::ids::SABERCLAW_GOLEM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Saberclaw Golem: {R}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SABERCLAW_GOLEM, "Saberclaw Golem", "{5}", &["Golem"], 4, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
            )
            .with_text("{R}: This creature gains first strike until end of turn."),
        )
}
