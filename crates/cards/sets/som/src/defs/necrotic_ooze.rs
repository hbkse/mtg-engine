use crate::ids::NECROTIC_OOZE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Necrotic Ooze: As long as this creature is on the battlefield, it has all activated abilities of all creature cards in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NECROTIC_OOZE, "Necrotic Ooze", "{2}{B}{B}", &["Ooze"], 4, 3)
        // Rule 613.1f: an ability-adding effect.
        .with_ability(Ability::Static(StaticAbility::has_abilities_of(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            false,
        )))
}
