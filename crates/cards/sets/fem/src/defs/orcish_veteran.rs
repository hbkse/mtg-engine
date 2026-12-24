use crate::helpers::*;
use crate::ids::ORCISH_VETERAN;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Orcish Veteran: This creature can't block white creatures with power 2 or greater.
// {R}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORCISH_VETERAN, "Orcish Veteran", "{2}{R}", &["Orc"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlockCreatures(
                ObjectFilter::creature().color(Color::White).min_power(2),
            ),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
            )
            .with_text("{R}: This creature gains first strike until end of turn."),
        )
}
