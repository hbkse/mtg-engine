use crate::helpers::*;
use crate::ids::AETHERFLUX_CONDUIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aetherflux Conduit: Whenever you cast a spell, you get an amount of {E} (energy counters) equal to the amount of mana spent to cast that spell.
// {T}, Pay fifty {E}: Draw seven cards. You may cast any number of spells from your hand without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AETHERFLUX_CONDUIT, "Aetherflux Conduit", "{6}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell()),
                vec![],
                Effect::energy(PlayerRef::Controller, mana_spent_on(Objects::Triggering)),
            )
            .with_text("Whenever you cast a spell, you get an amount of {E} (energy counters) equal to the amount of mana spent to cast that spell."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayEnergy(50)],
                vec![],
                Effect::seq(vec![
                    Effect::draw(7),
                    Effect::cast_any_number(
                        Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                        true,
                    ),
                ]),
            )
            .with_text("{T}, Pay fifty {E}: Draw seven cards. You may cast any number of spells from your hand without paying their mana costs."),
        )
}
