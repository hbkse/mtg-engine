use crate::helpers::*;
use crate::ids::GUST_SKIMMER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gust-Skimmer: {U}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUST_SKIMMER, "Gust-Skimmer", "{2}", &["Insect"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("{U}: This creature gains flying until end of turn."),
        )
}
