use crate::ids::CONDUIT_OF_RUIN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Conduit of Ruin: When you cast this spell, you may search your library for a colorless creature card with mana value 7 or greater, reveal it, then shuffle and put that card on top.
// The first creature spell you cast each turn costs {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CONDUIT_OF_RUIN, "Conduit of Ruin", "{6}", &["Eldrazi"], 5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::search_library(
                        ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .with(Predicate::ColorCount {
                                min: None,
                                max: Some(0),
                            })
                            .min_mana_value(7),
                        1,
                        CardDestination::TopOfLibrary,
                    )),
                },
            )
            .with_text("When you cast this spell, you may search your library for a colorless creature card with mana value 7 or greater, reveal it, then shuffle and put that card on top."),
        )
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().nth_among_spells_this_turn(
                1,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            amount: 2,
            per: None,
        }))
}
