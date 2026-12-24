use crate::ids::TETHMOS_HIGH_PRIEST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tethmos High Priest: Heroic — Whenever you cast a spell that targets this creature, return target creature card with mana value 2 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TETHMOS_HIGH_PRIEST,
        "Tethmos High Priest",
        "{2}{W}",
        &["Cat", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_own()
                    .max_mana_value(2),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, return target creature card with mana value 2 or less from your graveyard to the battlefield."),
    )
}
