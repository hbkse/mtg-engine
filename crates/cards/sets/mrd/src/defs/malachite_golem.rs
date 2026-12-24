use crate::helpers::*;
use crate::ids::MALACHITE_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Malachite Golem: {1}{G}: This creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MALACHITE_GOLEM, "Malachite Golem", "{6}", &["Golem"], 5, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            )
            .with_text("{1}{G}: This creature gains trample until end of turn."),
        )
}
