use crate::helpers::*;
use crate::ids::THRONE_OF_MAKINDI;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Throne of Makindi: {T}: Add {C}.
// {1}, {T}: Put a charge counter on this land.
// {T}, Remove a charge counter from this land: Add two mana of any one color. Spend this mana only to cast kicked spells.
pub fn card() -> CardDefinition {
    let charge = || CounterKind::Named("charge".into());
    CardDefinition::land(THRONE_OF_MAKINDI, "Throne of Makindi")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, charge(), 1),
            )
            .with_text("{1}, {T}: Put a charge counter on this land."),
        )
        .with_ability(Ability::mana_ability(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: charge(),
                    count: 1,
                },
            ],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: all_colors(),
                    count: 2,
                },
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().kicked()),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ))
}
