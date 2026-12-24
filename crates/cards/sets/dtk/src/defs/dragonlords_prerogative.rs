use crate::helpers::*;
use crate::ids::DRAGONLORDS_PREROGATIVE;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Dragonlord's Prerogative: As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
// If you revealed a Dragon card or controlled a Dragon as you cast this spell, this spell can't be countered.
// Draw four cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        DRAGONLORDS_PREROGATIVE,
        "Dragonlord's Prerogative",
        "{4}{U}{U}",
    )
    .with_ability(Ability::OptionalAdditionalCost(Cost::RevealFromHand(
        ObjectFilter::in_zone(FilterZone::Hand).subtype("Dragon"),
    )))
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: Condition::Any(vec![
            Condition::AdditionalCostPaid,
            Condition::WhenCast(Box::new(you_control_one(
                ObjectFilter::permanent().subtype("Dragon"),
            ))),
        ]),
        ability: Box::new(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )),
    }))
    .spell(vec![], Effect::draw(4))
}
