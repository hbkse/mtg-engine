use crate::helpers::*;
use crate::ids::MORPHLING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Morphling: {U}: Untap this creature.
// {U}: This creature gains flying until end of turn.
// {U}: This creature gains shroud until end of turn. (It can't be the target of spells or abilities.)
// {1}: This creature gets +1/-1 until end of turn.
// {1}: This creature gets -1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MORPHLING, "Morphling", "{3}{U}{U}", &["Shapeshifter"], 3, 3)
        .with_ability(
            Ability::activated(vec![mana("{U}")], vec![], Effect::Untap(Objects::This))
                .with_text("{U}: Untap this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("{U}: This creature gains flying until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Shroud),
            )
            .with_text("{U}: This creature gains shroud until end of turn."),
        )
        .with_ability(
            Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, -1))
                .with_text("{1}: This creature gets +1/-1 until end of turn."),
        )
        .with_ability(
            Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(-1, 1))
                .with_text("{1}: This creature gets -1/+1 until end of turn."),
        )
}
