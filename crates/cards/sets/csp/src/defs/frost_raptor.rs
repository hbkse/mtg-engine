use crate::helpers::*;
use crate::ids::FROST_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};

// Frost Raptor: Flying
// {S}{S}: This creature gains shroud until end of turn. ({S} can be paid with one mana from a snow source. A creature with shroud can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FROST_RAPTOR, "Frost Raptor", "{2}{U}", &["Bird"], 2, 2)
        .with_supertype(Supertype::Snow)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{S}{S}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Shroud),
            )
            .with_text("{S}{S}: This creature gains shroud until end of turn."),
        )
}
