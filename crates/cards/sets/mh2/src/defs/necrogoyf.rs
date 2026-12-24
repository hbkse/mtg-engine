use crate::helpers::*;
use crate::ids::NECROGOYF;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Necrogoyf: Necrogoyf's power is equal to the number of creature cards in all graveyards.
// At the beginning of each player's upkeep, that player discards a card.
// Madness {1}{B}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NECROGOYF, "Necrogoyf", "{3}{B}{B}", &["Lhurgoyf"], 0, 4)
        .star_pt(true, false)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: count(ObjectFilter::card_in_graveyard().with_type(CardType::Creature)),
                toughness: Amount::Fixed(4),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                discard_for(1, PlayerRef::Triggering),
            )
            .with_text("At the beginning of each player's upkeep, that player discards a card."),
        )
        .with_ability(Ability::madness("{1}{B}{B}"))
}
