use crate::ids::NECROSYNTHESIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Necrosynthesis: Enchant creature
// Enchanted creature has "Whenever another creature dies, put a +1/+1 counter on this creature."
// When enchanted creature dies, look at the top X cards of your library, where X is its power. Put one of those cards into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::aura(NECROSYNTHESIS, "Necrosynthesis", "{1}{B}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::dies(ObjectFilter::creature().other()),
                    vec![],
                    Effect::plus_one_counters_on_self(1),
                )
                .with_text("Whenever another creature dies, put a +1/+1 counter on this creature."),
            ),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::Aggregate {
                        over: Objects::Triggering,
                        what: Aggregate::TotalPowerAsLastExisted,
                    }),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("When enchanted creature dies, look at the top X cards of your library, where X is its power. Put one of those cards into your hand and the rest on the bottom of your library in a random order."),
        )
}
