use crate::helpers::*;
use crate::ids::TITANIUM_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Titanium Golem: {1}{W}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TITANIUM_GOLEM, "Titanium Golem", "{5}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
            )
            .with_text("{1}{W}: This creature gains first strike until end of turn."),
        )
}
