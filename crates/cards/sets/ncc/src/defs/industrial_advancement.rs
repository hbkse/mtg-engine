use crate::ids::INDUSTRIAL_ADVANCEMENT;
use mtg_engine_core::Name;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Industrial Advancement: At the beginning of your end step, you may sacrifice a creature. If you do, look at the top X cards of your library, where X is that creature's mana value. You may put a creature card from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INDUSTRIAL_ADVANCEMENT, "Industrial Advancement", "{3}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature(),
                    },
                    then: Some(Box::new(Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        // Rule 608.2h: its mana value as it last existed.
                        from: CardSource::TopOfLibraryAmount(Amount::Quantity {
                            of: Objects::Called(Name::PAID),
                            what: Quantity::ManaValue,
                        }),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![],
                    })),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your end step, you may sacrifice a creature. If you do, look at the top X cards of your library, where X is that creature's mana value. You may put a creature card from among them onto the battlefield. Put the rest on the bottom of your library in a random order."),
        )
}
