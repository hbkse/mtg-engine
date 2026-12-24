use crate::helpers::*;
use crate::ids::PATAGIA_GOLEM;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};

// Patagia Golem: {3}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PATAGIA_GOLEM, "Patagia Golem", "{4}", &["Golem"], 2, 3)
        .also_type(Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::gain_keyword(Objects::This, Flying),
            )
            .with_text("{3}: This creature gains flying until end of turn."),
        )
}
