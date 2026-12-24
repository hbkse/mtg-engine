use crate::ids::KODAMA_OF_THE_EAST_TREE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Kodama of the East Tree: Reach
// Whenever another permanent you control enters, if it wasn't put onto the battlefield with this ability, you may put a permanent card with equal or lesser mana value from your hand onto the battlefield.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KODAMA_OF_THE_EAST_TREE,
        "Kodama of the East Tree",
        "{4}{G}{G}",
        &["Spirit"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Partner])
    .with_ability(
        Ability::triggered_if(
            Trigger::enters(ObjectFilter::permanent().you_control().other()),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::permanent().linked_to_source(),
            })),
            vec![],
            // The permanent put onto the battlefield is linked to this one
            // before its entering is complete (603.6a), so the "if" sees it.
            Effect::AsOthersEnter {
                enter: Box::new(
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand()
                            .any_type(&CardType::PERMANENT_TYPES)
                            .max_mana_value_amount(Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::ManaValue,
                            }),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }
                    .named("entered"),
                ),
                with: Box::new(Effect::Link(Objects::named("entered"))),
            },
        )
        .with_text("Whenever another permanent you control enters, if it wasn't put onto the battlefield with this ability, you may put a permanent card with equal or lesser mana value from your hand onto the battlefield."),
    )
}
