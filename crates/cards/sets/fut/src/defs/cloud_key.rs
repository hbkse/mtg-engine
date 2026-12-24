use crate::ids::CLOUD_KEY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Cloud Key: As this artifact enters, choose artifact, creature, enchantment, instant, or sorcery.
// Spells you cast of the chosen type cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CLOUD_KEY, "Cloud Key", "{3}")
        // Rules 614.12a / 205.2a: a card type among those listed.
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::CardType,
            &["Artifact", "Creature", "Enchantment", "Instant", "Sorcery"],
        ))
        .with_ability(Ability::Static(StaticAbility::CostReductionBy {
            spells: ObjectFilter::spell().you_control().chosen_card_type(),
            amount: Amount::Fixed(1),
        }))
}
