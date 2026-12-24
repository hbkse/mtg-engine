use crate::ids::SANCTUM_OF_UGIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Sanctum of Ugin: {T}: Add {C}.
// Whenever you cast a colorless spell with mana value 7 or greater, you may sacrifice this land. If you do, search your library for a colorless creature card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let colorless = || Predicate::ColorCount {
        min: None,
        max: Some(0),
    };
    CardDefinition::land(SANCTUM_OF_UGIN, "Sanctum of Ugin")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with(colorless()).min_mana_value(7)),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::attached_self(),
                    },
                    then: Some(Box::new(Effect::search_library(
                        ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .with(colorless()),
                        1,
                        CardDestination::Hand,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you cast a colorless spell with mana value 7 or greater, you may sacrifice this land. If you do, search your library for a colorless creature card, reveal it, put it into your hand, then shuffle."),
        )
}
