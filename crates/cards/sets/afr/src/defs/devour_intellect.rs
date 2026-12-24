use crate::helpers::discard_for;
use crate::ids::DEVOUR_INTELLECT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Devour Intellect: Target opponent discards a card. If mana from a Treasure was spent to cast this spell, instead that player reveals their hand, you choose a nonland card from it, then that player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVOUR_INTELLECT, "Devour Intellect", "{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::if_else(
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ManaFromSourcesSpentToCast(
                        ObjectFilter::permanent().subtype("Treasure"),
                    ),
                },
                n: 1,
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
            discard_for(1, PlayerRef::Target(0)),
        ),
    )
}
