use crate::helpers::*;
use crate::ids::SECRETKEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Secretkeeper: As long as you have more cards in hand than each opponent, this creature gets +2/+2 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SECRETKEEPER, "Secretkeeper", "{3}{U}", &["Spirit"], 2, 2)
        .with_ability(self_static(
            more_cards_in_hand(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ))
        .with_ability(self_static(
            more_cards_in_hand(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Flying)),
            },
        ))
}
