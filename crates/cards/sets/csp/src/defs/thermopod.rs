use crate::helpers::*;
use crate::ids::THERMOPOD;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Thermopod: {S}: This creature gains haste until end of turn. ({S} can be paid with one mana from a snow source.)
// Sacrifice a creature: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THERMOPOD, "Thermopod", "{4}{R}", &["Slug"], 4, 3)
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::activated(
                vec![mana("{S}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Haste),
            )
            .with_text("{S}: This creature gains haste until end of turn."),
        )
        // Rule 605.1a: a mana ability.
        .with_ability(mana_ability(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )],
            Effect::add_mana(ManaType::Red),
        ))
}
