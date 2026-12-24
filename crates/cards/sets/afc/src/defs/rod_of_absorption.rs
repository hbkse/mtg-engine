use crate::helpers::*;
use crate::ids::ROD_OF_ABSORPTION;
use mtg_engine_core::Name;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Rod of Absorption: Whenever a player casts an instant or sorcery spell, exile it instead of putting it into a graveyard as it resolves.
// {X}, {T}, Sacrifice this artifact: You may cast any number of spells from among cards exiled with this artifact with total mana value X or less without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ROD_OF_ABSORPTION, "Rod of Absorption", "{2}{U}")
        .with_ability(
            // Rules 608.2n / 614.1a.
            Ability::triggered(
                Trigger::casts(Who::Any, instant_or_sorcery_spell()),
                vec![],
                Effect::ExileAsItResolves {
                    spells: Objects::Triggering,
                    counters: vec![],
                    plotted: false,
                    optional: false,
                    // Rule 607.2a: exiled with this artifact, for its last
                    // ability.
                    if_you_do: Some(Box::new(Effect::exiled_with(
                        Objects::Called(Name::EXILED),
                        Objects::This,
                    ))),
                },
            )
            .with_text("Whenever a player casts an instant or sorcery spell, exile it instead of putting it into a graveyard as it resolves."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{X}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::cast_any_number(Objects::ExiledWithThis, true)
                    .total_mana_value_at_most(Amount::X),
            )
            .with_text("{X}, {T}, Sacrifice this artifact: You may cast any number of spells from among cards exiled with this artifact with total mana value X or less without paying their mana costs."),
        )
}
