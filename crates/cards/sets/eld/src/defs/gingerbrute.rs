use crate::helpers::*;
use crate::ids::GINGERBRUTE;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gingerbrute: Haste
// {1}: This creature can't be blocked this turn except by creatures with haste.
// {2}, {T}, Sacrifice this creature: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GINGERBRUTE, "Gingerbrute", "{1}", &["Food", "Golem"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Haste])
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::restrict(
                    Objects::This,
                    Restriction::CantBeBlockedBy(ObjectFilter::creature().without_keyword(Haste)),
                ),
            )
            .with_text(
                "{1}: This creature can't be blocked this turn except by creatures with haste.",
            ),
        )
        .with_ability(food_ability("creature"))
}
