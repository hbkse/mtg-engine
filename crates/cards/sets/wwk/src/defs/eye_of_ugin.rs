use crate::helpers::*;
use crate::ids::EYE_OF_UGIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eye of Ugin: Colorless Eldrazi spells you cast cost {2} less to cast.
// {7}, {T}: Search your library for a colorless creature card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(EYE_OF_UGIN, "Eye of Ugin")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().subtype("Eldrazi").colorless().you_control(),
            amount: 2,
            per: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{7}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .colorless(),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("{7}, {T}: Search your library for a colorless creature card, reveal it, put it into your hand, then shuffle."),
        )
}
