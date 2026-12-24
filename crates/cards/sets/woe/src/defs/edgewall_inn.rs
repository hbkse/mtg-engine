use crate::helpers::*;
use crate::ids::EDGEWALL_INN;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Edgewall Inn: This land enters tapped.
// As this land enters, choose a color.
// {T}: Add one mana of the chosen color.
// {3}, {T}, Sacrifice this land: Return target card that has an Adventure from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(EDGEWALL_INN, "Edgewall Inn")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::ChosenColor { count: 1.into() },
            restriction: None,
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own().with_adventure(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{3}, {T}, Sacrifice this land: Return target card that has an Adventure from your graveyard to your hand."),
        )
}
