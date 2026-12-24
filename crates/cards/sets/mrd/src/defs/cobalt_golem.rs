use crate::helpers::*;
use crate::ids::COBALT_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Cobalt Golem: {1}{U}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COBALT_GOLEM, "Cobalt Golem", "{4}", &["Golem"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("{1}{U}: This creature gains flying until end of turn."),
        )
}
