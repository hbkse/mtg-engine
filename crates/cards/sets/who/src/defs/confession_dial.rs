use crate::helpers::creature_card_in_your_graveyard;
use crate::ids::CONFESSION_DIAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Confession Dial: When this artifact enters, surveil 3.
// {T}: Target legendary creature card in your graveyard gains escape until end of turn. The escape cost is equal to its mana cost plus exile three other cards from your graveyard. (You may cast it from your graveyard for its escape cost this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONFESSION_DIAL, "Confession Dial", "{3}")
        .with_ability(
            Ability::when_enters(Effect::surveil(3))
                .with_text("When this artifact enters, surveil 3."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().supertype(Supertype::Legendary),
                )],
                // Rules 702.138a / 613.1f.
                Effect::gain_ability(Objects::Target(0), Ability::escape_equal_to_mana_cost(3)),
            )
            .with_text("{T}: Target legendary creature card in your graveyard gains escape until end of turn. The escape cost is equal to its mana cost plus exile three other cards from your graveyard."),
        )
}
