use crate::helpers::*;
use crate::ids::APHETTO_DREDGING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aphetto Dredging: Return up to three target creature cards of the creature type of your choice from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(APHETTO_DREDGING, "Aphetto Dredging", "{3}{B}")
        .with_ability(Ability::AdditionalCost(Cost::ChooseCreatureType))
        .spell(
            // Ruling: the type is chosen before the targets.
            vec![
                TargetSpec::object(creature_card_in_your_graveyard().chosen_type())
                    .up_to(Amount::Fixed(3)),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
