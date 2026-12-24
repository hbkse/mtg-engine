use crate::helpers::*;
use crate::ids::URZAS_TOME;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Urza's Tome: {3}, {T}: Draw a card. Then discard a card unless you exile a historic card from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(URZAS_TOME, "Urza's Tome", "{2}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: ObjectFilter::card_in_graveyard().you_own().historic(),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Exile,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::when(
                        Condition::AmountEquals {
                            amount: mtg_engine_core::effect::Amount::named("taken"),
                            n: 0,
                        },
                        discard(1),
                    ),
                ]),
            )
            .with_text("{3}, {T}: Draw a card. Then discard a card unless you exile a historic card from your graveyard."),
        )
}
