use crate::helpers::*;
use crate::ids::THRONE_OF_ELDRAINE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Throne of Eldraine: As Throne of Eldraine enters, choose a color.
// {T}: Add four mana of the chosen color. Spend this mana only to cast monocolored spells of that color.
// {3}, {T}: Draw two cards. Spend only mana of the chosen color to activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THRONE_OF_ELDRAINE, "Throne of Eldraine", "{5}")
        .legendary()
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::ChosenColor {
                count: Amount::Fixed(4),
            },
            // Rules 105.2a, 106.6.
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().monocolored().chosen_color()),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                only_chosen_color: true,
                ..ActivatedAbility::new(vec![mana("{3}"), Cost::Tap], vec![], Effect::draw(2))
            })
            .with_text("{3}, {T}: Draw two cards. Spend only mana of the chosen color to activate this ability."),
        )
}
