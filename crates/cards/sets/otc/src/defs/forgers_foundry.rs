use crate::helpers::*;
use crate::ids::FORGERS_FOUNDRY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRider, ManaType};

// Forger's Foundry: {T}: Add {U}. When you spend this mana to cast an instant or sorcery spell with mana value 3 or less, you may exile that spell instead of putting it into its owner's graveyard as it resolves.
// {3}{U}{U}, {T}: You may cast any number of spells from among cards exiled with this artifact without paying their mana costs. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FORGERS_FOUNDRY, "Forger's Foundry", "{2}{U}")
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Blue]),
            restriction: None,
            // Rules 106.6 / 603.7a: a delayed ability as the spell is cast;
            // whether to exile it is chosen as the spell resolves.
            rider: Some(ManaRider::WhenSpent {
                spells: instant_or_sorcery_spell().max_mana_value(3),
                effect: Box::new(Effect::ExileAsItResolves {
                    spells: Objects::Triggering,
                    counters: vec![],
                    plotted: false,
                    // Rule 607.2a: exiled with this artifact.
                    if_you_do: Some(Box::new(Effect::exiled_with(
                        Objects::named("exiled"),
                        Objects::This,
                    ))),
                    optional: true,
                }),
                on_ability: None,
this_turn: false,
}),
            persistent: false,
        }))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                ..ActivatedAbility::new(
                    vec![mana("{3}{U}{U}"), Cost::Tap],
                    vec![],
                    Effect::cast_any_number(Objects::ExiledWithThis, true),
                )
            })
            .with_text("{3}{U}{U}, {T}: You may cast any number of spells from among cards exiled with this artifact without paying their mana costs. Activate only as a sorcery."),
        )
}
